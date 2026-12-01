//! Events kept in Postgres, in the table the first migration made.
//!
//! The store has no connection of its own. It asks the unit of work for the one the request it is
//! serving is running on, so what it appends is committed or rolled back with everything else the
//! command did, and appending or reading where no request is being served is refused by the unit of
//! work, as it is for anything else that asks.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use sqlx::Row;

use crate::event_registry::{EventRegistry, KeptEvent};
use crate::unit_of_work::UnitOfWork;

/// An event store over the events table, writing events down and reading them back by `registry`.
pub struct PostgresEventStore<R: EventRegistry> {
    unit_of_work: Arc<UnitOfWork>,
    registry: R,
}

impl<R: EventRegistry> PostgresEventStore<R> {
    /// A store over `unit_of_work`, which knows the kinds of event `registry` does.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>, registry: R) -> Self {
        Self {
            unit_of_work,
            registry,
        }
    }
}

fn concurrency(stream: &str, expected: u64) -> Failure {
    Box::new(Refused::new(
        "EventStore.Concurrency",
        format!("{stream} is not at version {expected}, where the append expected it."),
    ))
}

// 23505 is unique_violation, and this is the only key an append can break: another command found
// the stream at the same version and got its append in first. The check before could not see it,
// because it had not committed; the key could, and made this one wait until it had. It is the
// same refusal as any other append expecting a version the stream is not at, because a caller
// retries on that and would not know to retry on a database error.
fn is_the_version_taken(failure: &sqlx::Error) -> bool {
    failure.as_database_error().is_some_and(|database| {
        database.code().as_deref() == Some("23505")
            && database.constraint() == Some("one_event_per_version")
    })
}

#[async_trait]
impl<R: EventRegistry> EventStore for PostgresEventStore<R> {
    type Event = R::Event;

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

        let mut connection = self.unit_of_work.connection()?;
        let version: i32 = sqlx::query_scalar(
            "select coalesce(max(version), 0)::int from events where stream_id = $1",
        )
        .bind(stream)
        .fetch_one(connection.get())
        .await?;
        if u64::try_from(version) != Ok(expected_version) {
            return Err(concurrency(stream, expected_version));
        }

        // Inserted inside a savepoint, so that a key broken by a race leaves the request's
        // transaction as usable as the version check above does. Postgres would otherwise abort the
        // whole of it, and a command could not load the thing again in it and decide again, which is
        // what a refusal for concurrency asks of it.
        let mut appending = sqlx::Connection::begin(connection.get()).await?;
        for (offset, kept) in (1_u64..).zip(&written) {
            // Refused rather than wrapped where it would not fit the table's column.
            let next = i32::try_from(expected_version + offset)?;
            let inserted = sqlx::query(
                "insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)",
            )
            .bind(stream)
            .bind(next)
            .bind(&kept.name)
            .bind(&kept.data)
            .execute(&mut *appending)
            .await;
            // Returning drops the savepoint's transaction, which rolls back to the savepoint.
            if let Err(failure) = inserted {
                return Err(if is_the_version_taken(&failure) {
                    concurrency(stream, expected_version)
                } else {
                    Box::new(failure)
                });
            }
        }
        appending.commit().await?;
        Ok(())
    }

    async fn get_events(&self, stream: &str) -> Result<Vec<R::Event>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let rows =
            sqlx::query("select name, data from events where stream_id = $1 order by version")
                .bind(stream)
                .fetch_all(connection.get())
                .await?;
        rows.iter()
            .map(|row| {
                let kept = KeptEvent {
                    name: row.try_get("name")?,
                    data: row.try_get("data")?,
                };
                self.registry
                    .read_back(&kept)
                    .map_err(|refusal| Box::new(refusal) as Failure)
            })
            .collect()
    }
}
