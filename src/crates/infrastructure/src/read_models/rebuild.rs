//! Every read model the site has, made again from every event kept, in one transaction
//! (`read_models/rebuild.feature`); and what a rebuild says of how far it has got, which the script
//! that runs one turns into what it says to an administrator (`cli/rebuild_read_models.feature`).
//!
//! Each read model is emptied once, and then handed each stream, whole, one at a time. Which stream
//! comes first says nothing, so each has to work whichever it is, which each read model's own
//! feature holds.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_address_hasher::EmailAddressHasher;
use croquetscores_domain::events::Event;
use sqlx::{AssertSqlSafe, PgConnection};

use crate::database::unit_of_work::UnitOfWork;
use crate::events::site_events::SiteEvents;
use crate::postgres::event_store::PostgresEventStore;
use crate::read_models::account_names::AccountNames;
use crate::read_models::accounts_by_api_key::AccountsByApiKey;
use crate::read_models::accounts_by_email_address::AccountsByEmailAddress;
use crate::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use crate::read_models::accounts_by_role::AccountsByRole;
use crate::read_models::commentaries_by_tournament::CommentariesByTournament;
use crate::read_models::competition_games::CompetitionGames;
use crate::read_models::confirmed_accounts::ConfirmedAccounts;
use crate::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use crate::read_models::search_by_website::SearchByWebsite;
use crate::read_models::tournament_contents::TournamentContents;
use crate::read_models::tournaments::Tournaments;
use crate::read_models::tournaments_by_account::TournamentsByAccount;
use crate::read_models::tournaments_by_address::TournamentsByAddress;

/// How many streams, and how many events in them: what a rebuild has to do, and how much of it is
/// done. Both, since a stream can hold one event or hundreds, and how long a rebuild takes goes by
/// the events.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StreamsAndEvents {
    /// How many streams.
    pub streams: u64,
    /// How many events they hold.
    pub events: u64,
}

/// What a rebuild of the read models says of how far it has got, as it goes.
#[async_trait]
pub trait RebuildProgress: Send {
    /// Told how many streams there are, and how many events they hold, before any read model is
    /// touched.
    async fn counted(&mut self, total: StreamsAndEvents);

    /// Told, as each hundred streams read has been handed to every read model, how many streams
    /// and events are done. Waited for, so that what it does is done before the next hundred is
    /// read.
    async fn done(&mut self, completed: StreamsAndEvents);
}

/// What the read models are made again with, which answers how many events it read. A trait, so
/// that the script that runs it can be given one that takes as long as a scenario says.
#[async_trait]
pub trait Rebuilding: Send + Sync {
    /// Makes the read models again, telling `progress` how far it has got.
    ///
    /// # Errors
    ///
    /// Whatever stopped it, having changed nothing.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure>;
}

// A read model that can be made again from every event kept. Each read model has these as methods
// of its own, which this hands on to, so that the rebuild can hold them in one list.
#[async_trait]
trait RebuildableReadModel: Send + Sync {
    async fn clear(&self) -> Result<(), Failure>;

    // Panics where the read model's own `rebuild_from_stream` does.
    async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure>;

    // What is left to do once every stream has been handed over, where there is any.
    async fn finish_rebuild(&self) -> Result<(), Failure> {
        Ok(())
    }
}

macro_rules! rebuildable {
    ($($read_model:ty),+ $(,)?) => {
        $(
            #[async_trait]
            impl RebuildableReadModel for $read_model {
                /// Empties the read model, to be rebuilt from the events.
                async fn clear(&self) -> Result<(), Failure> {
                    <$read_model>::clear(self).await
                }

                /// Makes the rows of `stream` again from `events`, in the order they were kept.
                ///
                /// # Panics
                ///
                /// Where the read model's own `rebuild_from_stream` does, which is never in
                /// practice.
                async fn rebuild_from_stream(
                    &self,
                    stream: &str,
                    events: &[Event],
                ) -> Result<(), Failure> {
                    <$read_model>::rebuild_from_stream(self, stream, events).await
                }
            }
        )+
    };
}

rebuildable!(
    AccountsByEmailAddress,
    AccountNames,
    AccountsByGoogleAccount,
    AccountsByApiKey,
    AccountsByRole,
    ConfirmedAccounts,
    Tournaments,
    TournamentsByAddress,
    TournamentsByAccount,
    ManagerNotesByTournament,
    CommentariesByTournament,
);

// The read models with something left to do once every stream is handed over. The contents and the
// games each noted standings that were to be made, made once from the whole
// (`competition_standings.rs`): whichever is finished first makes them all, and the other finds
// nothing left noted. The search works out the people of every website (`people_by_website.rs`).
macro_rules! rebuildable_and_finished {
    ($($read_model:ty),+ $(,)?) => {
        $(
            #[async_trait]
            impl RebuildableReadModel for $read_model {
                /// Empties the read model, to be rebuilt from the events.
                async fn clear(&self) -> Result<(), Failure> {
                    <$read_model>::clear(self).await
                }

                /// Makes the rows of `stream` again from `events`, in the order they were kept.
                ///
                /// # Panics
                ///
                /// Where the read model's own `rebuild_from_stream` does, which is never in
                /// practice.
                async fn rebuild_from_stream(
                    &self,
                    stream: &str,
                    events: &[Event],
                ) -> Result<(), Failure> {
                    <$read_model>::rebuild_from_stream(self, stream, events).await
                }

                /// Does what is left once every stream has been handed over.
                async fn finish_rebuild(&self) -> Result<(), Failure> {
                    <$read_model>::finish_rebuild(self).await
                }
            }
        )+
    };
}

rebuildable_and_finished!(TournamentContents, CompetitionGames, SearchByWebsite);

// A few streams are read at a time and each handed to every read model in turn, so that the whole of
// the event store is never held at once. How far it has got is said once each read is done with and
// not after every stream, since a read is the unit the work is done in.
const STREAMS_TO_A_READ: usize = 100;

// The tables are emptied and filled in this one transaction, so Postgres has been told nothing of
// how big they are and plans every statement for tables that are almost empty: a few thousand
// streams in, it is scanning hundreds of thousands of rows to find a few, once for each event. Told
// of what has been written, it uses the indexes. A table's own statistics are read by the same
// transaction that gathers them.
//
// Every 500 and not every 5,000, since the streams come in the order of their names and so a kind
// at a time, the tournaments last, and a table fills only while its kind is handed over. Told every
// 5,000, every tournament of a database could be made between two tellings, each found by reading
// the whole table and every row it had been in the transaction: 3,000 tournaments took 8.7 minutes,
// and 4.9 told every 500 (read_models/rebuild.feature). Not after every stream, since telling it
// takes a little under half a second each time on a database of that size.
const STREAMS_TO_AN_ANALYSIS: u64 = 500;

// The tables a rebuild does not fill, which analysing would only cost time on. Every other table is
// analysed, so that a table added later is analysed until it is named here, which costs a little
// time and nothing else, where one left out would be planned for as if it were empty. The events
// are not a read model, and are analysed by the database as they are written. The tables the import
// keeps are never touched, and those of the help are not made from events.
const NOT_MADE_AGAIN: &[&str] = &[
    "events",
    "account_keys",
    "schema_migrations",
    "sessions",
    "email_queue",
    "emails_written",
    "handled_requests",
    "failed_sign_ins",
    "password_reset_askings",
    "ac_world_ranking_players",
    "gc_world_ranking_players",
];

/// Every read model the site has, made again from the events `events` keeps. A read model added
/// later is added to the list here: one left out would be left as it was by every rebuild, and
/// nothing would say so.
pub struct ReadModelsRebuild {
    unit_of_work: Arc<UnitOfWork>,
    events: PostgresEventStore<SiteEvents>,
    read_models: Vec<Box<dyn RebuildableReadModel>>,
    streams_to_an_analysis: u64,
}

impl std::fmt::Debug for ReadModelsRebuild {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReadModelsRebuild")
            .finish_non_exhaustive()
    }
}

impl ReadModelsRebuild {
    /// Every read model over `unit_of_work`, made again from what `events` reads back, which is
    /// the site's store with its sealing, so that what is personal in an account's events is read
    /// as it was written. Email addresses are hashed with `hasher`, and Google accounts with `key`,
    /// the key email addresses are hashed with, as the site's own read models hash them.
    #[must_use]
    pub fn new(
        unit_of_work: Arc<UnitOfWork>,
        events: PostgresEventStore<SiteEvents>,
        hasher: Arc<dyn EmailAddressHasher>,
        key: &str,
    ) -> Self {
        let on = || Arc::clone(&unit_of_work);
        let read_models: Vec<Box<dyn RebuildableReadModel>> = vec![
            Box::new(AccountsByEmailAddress::new(on(), hasher)),
            Box::new(AccountNames::new(on())),
            Box::new(AccountsByGoogleAccount::new(on(), key)),
            Box::new(AccountsByApiKey::new(on())),
            Box::new(AccountsByRole::new(on())),
            Box::new(ConfirmedAccounts::new(on())),
            Box::new(Tournaments::new(on())),
            Box::new(TournamentsByAddress::new(on())),
            Box::new(TournamentsByAccount::new(on())),
            Box::new(SearchByWebsite::new(on())),
            Box::new(TournamentContents::new(on())),
            Box::new(CompetitionGames::new(on())),
            Box::new(ManagerNotesByTournament::new(on())),
            Box::new(CommentariesByTournament::new(on())),
        ];
        Self {
            unit_of_work,
            events,
            read_models,
            streams_to_an_analysis: STREAMS_TO_AN_ANALYSIS,
        }
    }

    /// The same rebuild, telling Postgres what has been written every `streams` streams in place
    /// of every 500, so that a scenario can see it told after fewer streams than that.
    #[must_use]
    pub fn analysing_every(mut self, streams: u64) -> Self {
        self.streams_to_an_analysis = streams.max(1);
        self
    }

    async fn rebuild_inside(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        let streams = self.events.stream_ids().await?;
        progress
            .counted(StreamsAndEvents {
                streams: u64::try_from(streams.len())?,
                events: self.events.event_count().await?,
            })
            .await;
        for read_model in &self.read_models {
            read_model.clear().await?;
        }
        let mut completed = StreamsAndEvents::default();
        for these in streams.chunks(STREAMS_TO_A_READ) {
            let before = completed.streams;
            for (stream, kept) in self.events.read_streams(these).await? {
                for read_model in &self.read_models {
                    read_model.rebuild_from_stream(&stream, &kept).await?;
                }
                completed.events += u64::try_from(kept.len())?;
                completed.streams += 1;
            }
            let every = self.streams_to_an_analysis;
            if completed.streams / every > before / every {
                self.analyse_what_is_filled().await?;
            }
            // Said once Postgres has been told, so that the time telling it took is counted with the
            // streams it was told of, and not with the hundred after.
            progress.done(completed).await;
        }
        for read_model in &self.read_models {
            read_model.finish_rebuild().await?;
        }
        Ok(completed.events)
    }

    async fn analyse_what_is_filled(&self) -> Result<(), Failure> {
        let names =
            tables_made_again(self.unit_of_work.connection_after_sending().await?.get()).await?;
        if names.is_empty() {
            return Ok(());
        }
        sqlx::raw_sql(AssertSqlSafe(format!("analyze {}", names.join(", "))))
            .execute(self.unit_of_work.connection_after_sending().await?.get())
            .await?;
        Ok(())
    }
}

/// The tables a rebuild fills, read from the database `connection` is to, each quoted, ready to be
/// written into a statement: every table but those a rebuild leaves alone, so that a table added
/// later is counted among them until it is named as one of those. Public so that a scenario that
/// empties every read model empties these and no others (`rebuilding_read_models.feature`).
///
/// # Errors
///
/// The database's failure.
pub async fn tables_made_again(connection: &mut PgConnection) -> Result<Vec<String>, Failure> {
    let not_made_again: Vec<String> = NOT_MADE_AGAIN.iter().map(|&each| each.to_owned()).collect();
    let tables: Vec<String> = sqlx::query_scalar(
        "select tablename::text from pg_tables
          where schemaname = 'public'
            and tablename <> all($1)
            and tablename not like 'import%'
            and tablename not like 'help%'",
    )
    .bind(&not_made_again)
    .fetch_all(connection)
    .await?;
    // The names are the database's own, read just now, and each is quoted.
    Ok(tables
        .iter()
        .map(|table| format!("\"{}\"", table.replace('"', "\"\"")))
        .collect())
}

#[async_trait]
impl Rebuilding for ReadModelsRebuild {
    // One transaction, so that a rebuild that fails leaves every read model as it was, and one that
    // is running is not seen half done. What a read model writes of each event goes through the
    // unit of work, so it is kept back and sent together, since what a rebuild costs is mostly the
    // asking and not the writing (batching_connection.feature), and what the rebuild reads asks for
    // its connection once they are sent. The standings made once at the end, and the world ranking
    // ids looked for again, are read and written on the connection once what was kept back is sent,
    // since each writes from what it has just read.
    /// Makes the read models again, telling `progress` how far it has got.
    ///
    /// # Panics
    ///
    /// Where `read_streams` does, as it says. Otherwise never in practice, as the read models' own
    /// `rebuild_from_stream` say: an HMAC takes a key of any length, an event is made of what JSON
    /// can say, the bye's id is an id, and the tables of countries make countries.
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        self.unit_of_work
            .in_transaction(|| {
                self.unit_of_work
                    .batching_writes(|| self.rebuild_inside(progress))
            })
            .await
    }
}
