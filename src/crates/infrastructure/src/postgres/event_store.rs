//! Events kept in Postgres, in the table the first migration made.
//!
//! The store has no connection of its own. It asks the unit of work for the one the request it is
//! serving is running on, so what it appends is committed or rolled back with everything else the
//! command did, and appending or reading where no request is being served is refused by the unit of
//! work, as it is for anything else that asks.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::refused::Refused;
use sqlx::Row;

use crate::database::batching_connection::without_null_characters;
use crate::database::unit_of_work::UnitOfWork;
use crate::events::event_registry::{EventRegistry, KeptEvent};

/// An event store over the events table, writing events down and reading them back by `registry`.
pub struct PostgresEventStore<R: EventRegistry> {
    unit_of_work: Arc<UnitOfWork>,
    registry: R,
    sealing: Arc<dyn KeptEventSealing>,
}

impl<R: EventRegistry> std::fmt::Debug for PostgresEventStore<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PostgresEventStore")
            .finish_non_exhaustive()
    }
}

/// What is done to an event between being written down and being kept, and between being read and
/// being read back: encrypting what is personal in it, say. Given the stream it belongs to, since
/// that decides whose it is. It may ask for the request's connection itself, so the store lets go of
/// the connection before asking it.
#[async_trait]
pub trait KeptEventSealing: Send + Sync + 'static {
    /// Every one of `kept`, events appended to `stream` together, as each is to be kept. Given the
    /// whole of the append at once, since what one event means for how another is kept is the
    /// sealing's to say: an account forgotten in the same append as its name was changed keeps
    /// neither name.
    ///
    /// # Errors
    ///
    /// The sealing's own failure, which fails the append.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn seal_all(&self, stream: &str, kept: Vec<KeptEvent>)
    -> Result<Vec<KeptEvent>, Failure>;

    /// Every one of `kept`, events of `stream` in the order they were kept, as they were written
    /// down.
    ///
    /// # Errors
    ///
    /// The sealing's own failure, which fails the reading.
    async fn open_all(&self, stream: &str, kept: Vec<KeptEvent>)
    -> Result<Vec<KeptEvent>, Failure>;
}

/// Kept as it was written down, for a store that seals nothing.
#[derive(Debug)]
pub struct AsItIs;

#[async_trait]
impl KeptEventSealing for AsItIs {
    async fn seal_all(
        &self,
        _stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        Ok(kept)
    }

    async fn open_all(
        &self,
        _stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        Ok(kept)
    }
}

/// Several sealings, each given what the one before it made of an append, and a reading opened by
/// each in the other order. The site keeps two, which never touch the same events: an account's
/// personal fields sealed with its own key, and a tournament's players' names rewritten as they are
/// anonymised.
pub struct InTurn(pub Vec<Arc<dyn KeptEventSealing>>);

impl fmt::Debug for InTurn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("InTurn").finish_non_exhaustive()
    }
}

#[async_trait]
impl KeptEventSealing for InTurn {
    async fn seal_all(
        &self,
        stream: &str,
        mut kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        for sealing in &self.0 {
            kept = sealing.seal_all(stream, kept).await?;
        }
        Ok(kept)
    }

    async fn open_all(
        &self,
        stream: &str,
        mut kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        for sealing in self.0.iter().rev() {
            kept = sealing.open_all(stream, kept).await?;
        }
        Ok(kept)
    }
}

impl<R: EventRegistry> PostgresEventStore<R> {
    /// A store over `unit_of_work`, which knows the kinds of event `registry` does, and keeps them as
    /// they are written down.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>, registry: R) -> Self {
        Self::sealed(unit_of_work, registry, Arc::new(AsItIs))
    }

    /// A store as [`Self::new`] makes one, which keeps events sealed by `sealing`.
    #[must_use]
    pub fn sealed(
        unit_of_work: Arc<UnitOfWork>,
        registry: R,
        sealing: Arc<dyn KeptEventSealing>,
    ) -> Self {
        Self {
            unit_of_work,
            registry,
            sealing,
        }
    }
}

impl<R: EventRegistry> PostgresEventStore<R> {
    /// Every stream there is, by its name, in the order of the names, which says nothing of when it
    /// was begun. What rebuilding the read models counts its work in (`read_models/rebuild.feature`).
    /// Not part of the event store the application is handed, since no command or query has any
    /// business reading every stream.
    ///
    /// # Errors
    ///
    /// As `events` fails for want of a request being served, or the database's own failure.
    pub async fn stream_ids(&self) -> Result<Vec<String>, Failure> {
        Ok(
            sqlx::query_scalar("select distinct stream_id from events order by stream_id")
                .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
                .await?,
        )
    }

    /// How many events there are, in every stream. What rebuilding the read models says how far it
    /// has got in (`read_models/rebuild.feature`), and not part of the event store the application
    /// is handed, as `stream_ids` is not.
    ///
    /// # Errors
    ///
    /// As `stream_ids` does.
    pub async fn event_count(&self) -> Result<u64, Failure> {
        let count: i64 = sqlx::query_scalar("select count(*) from events")
            .fetch_one(self.unit_of_work.connection_after_sending().await?.get())
            .await?;
        Ok(u64::try_from(count)?)
    }

    /// The events of each of `streams`, each stream's in the order they were kept, in the order the
    /// streams were asked for, whether or not a stream has any. Read in one asking, since what it
    /// costs to ask is more than what it costs to read a stream is long, and a rebuild asks for a
    /// handful at a time rather than one. Writes the request has kept back are sent first, as they
    /// are by `stream_ids`, so that a rebuild that batches what it writes can go on to read the next
    /// streams.
    ///
    /// # Errors
    ///
    /// As `events` fails, for any one of the streams.
    ///
    /// # Panics
    ///
    /// Where `EventRegistry::read_back` does, as it says an implementation may.
    pub async fn read_streams(
        &self,
        streams: &[String],
    ) -> Result<Vec<(String, Vec<R::Event>)>, Failure> {
        let rows = sqlx::query(
            "select stream_id, name, data from events where stream_id = any($1)
              order by stream_id, version",
        )
        .bind(streams)
        .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
        .await?;
        let mut by_stream: HashMap<String, Vec<KeptEvent>> = HashMap::new();
        for row in &rows {
            by_stream
                .entry(row.try_get("stream_id")?)
                .or_default()
                .push(KeptEvent {
                    name: row.try_get("name")?,
                    data: row.try_get("data")?,
                });
        }
        let mut read = Vec::with_capacity(streams.len());
        for stream in streams {
            // Cloned rather than taken, so that a stream asked for twice is read the same both times.
            let kept = by_stream.get(stream).cloned().unwrap_or_default();
            let events = self
                .sealing
                .open_all(stream, kept)
                .await?
                .iter()
                .map(|kept| {
                    self.registry
                        .read_back(kept)
                        .map_err(|refusal| Box::new(refusal) as Failure)
                })
                .collect::<Result<Vec<R::Event>, Failure>>()?;
            read.push((stream.clone(), events));
        }
        Ok(read)
    }
}

// How an append inside its savepoint failed: an event's version taken by a race, which is a refusal
// for concurrency; the account's key made already, which is a race or a key left behind, told apart
// once the savepoint is rolled back; or anything else, which is handed back as it is.
#[derive(Debug)]
enum Appending {
    Taken,
    // The account the stream belongs to already has a key: another append beginning it got in
    // first, or a key was left behind for a stream with no events.
    KeyAlreadyMade,
    Failed(Failure),
}

impl fmt::Display for Appending {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken => formatter.write_str("The version the append expected was taken."),
            Self::KeyAlreadyMade => formatter.write_str("The account already has a key."),
            Self::Failed(failure) => failure.fmt(formatter),
        }
    }
}

impl std::error::Error for Appending {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Failed(failure) => Some(&**failure),
            Self::Taken | Self::KeyAlreadyMade => None,
        }
    }
}

impl From<Failure> for Appending {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

impl<R: EventRegistry> PostgresEventStore<R> {
    async fn seal_and_insert(
        &self,
        stream: &str,
        expected_version: u64,
        written: Vec<KeptEvent>,
    ) -> Result<(), Appending> {
        // What an event says is kept without a null character, which Postgres keeps in no text
        // and refuses the append for, failing the command with it (`postgres/event_store.feature`).
        // The site leaves them out of what it is sent; this is for one that came in another way.
        // Left out before sealing, since a personal field is kept encrypted, where it cannot be
        // seen, and would come back holding the character when it is read.
        let written = written
            .into_iter()
            .map(|kept| KeptEvent {
                data: without_null_characters(kept.data),
                ..kept
            })
            .collect();
        let sealed = self
            .sealing
            .seal_all(stream, written)
            .await
            .map_err(|failure| match failure.downcast_ref::<sqlx::Error>() {
                Some(database) if is_the_account_key_taken(database) => Appending::KeyAlreadyMade,
                _ => Appending::Failed(failure),
            })?;
        for (offset, kept) in (1_u64..).zip(&sealed) {
            // Refused rather than wrapped where it would not fit the table's column.
            let next = i32::try_from(expected_version + offset)
                .map_err(|failure| Appending::Failed(Box::new(failure)))?;
            let inserted = sqlx::query(
                "insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)",
            )
            .bind(stream)
            .bind(next)
            .bind(&kept.name)
            .bind(&kept.data)
            .execute(self.unit_of_work.connection()?.get())
            .await;
            if let Err(failure) = inserted {
                return Err(if is_the_version_taken(&failure) {
                    Appending::Taken
                } else {
                    Appending::Failed(Box::new(failure))
                });
            }
        }
        Ok(())
    }
}

impl<R: EventRegistry> PostgresEventStore<R> {
    // An account key already made for the stream, told apart once the savepoint is rolled back: a
    // stream that has moved on since it was checked had a race, lost to an append that began the
    // same account, and is refused as coming too late; one that has not has a key left behind with
    // no events, which is something gone wrong and not a race, and is refused as that, so that no
    // caller retries it, and no new account is ever given an old one's key.
    async fn key_already_made(&self, stream: &str, expected_version: u64) -> Failure {
        let version: Result<i32, Failure> = async {
            Ok(sqlx::query_scalar(
                "select coalesce(max(version), 0)::int from events where stream_id = $1",
            )
            .bind(stream)
            .fetch_one(self.unit_of_work.connection()?.get())
            .await?)
        }
        .await;
        match version {
            Ok(version) if u64::try_from(version) == Ok(expected_version) => {
                Box::new(Refused::new(
                    "AccountKeys.KeyAlreadyMade",
                    format!(
                        "{stream} already has a key, and its stream holds no events: a key left behind, and no new account is given it."
                    ),
                ))
            }
            Ok(_) => concurrency(stream, expected_version),
            Err(failure) => failure,
        }
    }
}

fn is_the_account_key_taken(failure: &sqlx::Error) -> bool {
    failure.as_database_error().is_some_and(|database| {
        database.code().as_deref() == Some("23505")
            && database.constraint() == Some("account_keys_pkey")
    })
}

fn concurrency(stream: &str, expected: u64) -> Failure {
    Box::new(Refused::new(
        "EventStore.Concurrency",
        format!("{stream} is not at version {expected}, where the append expected it."),
    ))
}

// 23505 is unique_violation, and this is the events' key, which an append breaks where another
// command found the stream at the same version and got its append in first. The check before could not see it,
// because it had not committed; the key could, and made this one wait until it had. It is the same
// refusal as any other append expecting a version the stream is not at, because a caller retries on
// that and would not know to retry on a database error.
fn is_the_version_taken(failure: &sqlx::Error) -> bool {
    failure.as_database_error().is_some_and(|database| {
        database.code().as_deref() == Some("23505")
            && database.constraint() == Some("one_event_per_version")
    })
}

#[async_trait]
impl<R: EventRegistry> EventStore for PostgresEventStore<R> {
    type Event = R::Event;

    /// Appends `events` to the stream, which must be at `expected_version`: the number of events it
    /// holds, 0 for one nobody has written to.
    ///
    /// # Panics
    ///
    /// Where the registry's `write_down` or the sealing's `seal_all` does, as
    /// `EventRegistry::write_down` and `KeptEventSealing::seal_all` say.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[R::Event],
    ) -> Result<(), Failure> {
        if events.is_empty() {
            return Err(Box::new(Refused::new(
                "EventStore.NothingToAppend",
                format!("Nothing was given to append to {stream}."),
            )));
        }

        // Every event is written down before anything is written, so that one the store could never
        // read back refuses the whole append rather than leaving the others kept around a gap.
        let written = events
            .iter()
            .map(|event| self.registry.write_down(event))
            .collect::<Result<Vec<KeptEvent>, Refused>>()?;

        let version: i32 = sqlx::query_scalar(
            "select coalesce(max(version), 0)::int from events where stream_id = $1",
        )
        .bind(stream)
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        if u64::try_from(version) != Ok(expected_version) {
            return Err(concurrency(stream, expected_version));
        }

        // Sealed and inserted inside a savepoint, so that an append refused leaves nothing behind
        // and the request's transaction as usable as the version check above does. Sealing may write
        // things of its own, an account's key made as its registering is sealed, or its events
        // rewritten as its forgetting is, and those go with a refused append, as the events do. A key
        // broken by a race, the events' own or an account key's, would otherwise abort the whole of
        // the transaction, and a command could not load the thing again in it and decide again,
        // which is what a refusal for concurrency asks of it. Written as statements, and not as a
        // transaction of the library's, since sealing asks for the request's connection itself.
        sqlx::query("savepoint appending")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        let appended = self
            .seal_and_insert(stream, expected_version, written)
            .await;
        match appended {
            Ok(()) => {
                sqlx::query("release savepoint appending")
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                Ok(())
            }
            // Rolled back to the savepoint, and the append's own failure handed back whatever came
            // of that: a rollback that failed, on a connection gone, says nothing of why the append
            // was refused, and a caller that retries on a refusal for concurrency has to be told it.
            Err(failure) => {
                if let Ok(mut connection) = self.unit_of_work.connection() {
                    let _ = sqlx::query("rollback to savepoint appending")
                        .execute(connection.get())
                        .await;
                }
                Err(match failure {
                    Appending::Taken => concurrency(stream, expected_version),
                    Appending::KeyAlreadyMade => {
                        self.key_already_made(stream, expected_version).await
                    }
                    Appending::Failed(failure) => failure,
                })
            }
        }
    }

    /// Every event in the stream, in the order it was appended, none where nobody has written to
    /// it.
    ///
    /// # Panics
    ///
    /// Where `EventRegistry::read_back` does, as it says an implementation may.
    async fn events(&self, stream: &str) -> Result<Vec<R::Event>, Failure> {
        let rows =
            sqlx::query("select name, data from events where stream_id = $1 order by version")
                .bind(stream)
                .fetch_all(self.unit_of_work.connection()?.get())
                .await?;
        let kept = rows
            .iter()
            .map(|row| {
                Ok(KeptEvent {
                    name: row.try_get("name")?,
                    data: row.try_get("data")?,
                })
            })
            .collect::<Result<Vec<KeptEvent>, Failure>>()?;
        self.sealing
            .open_all(stream, kept)
            .await?
            .iter()
            .map(|kept| {
                self.registry
                    .read_back(kept)
                    .map_err(|refusal| Box::new(refusal) as Failure)
            })
            .collect()
    }
}
