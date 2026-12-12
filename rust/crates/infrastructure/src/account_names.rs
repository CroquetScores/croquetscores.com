//! What each account is called (`account_names.feature`), kept as an account is confirmed, brought
//! over or renamed, and taken away when it is forgotten, so that nothing of the person is kept here
//! once they are.
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::accounts::account_names::AccountNames as Asked;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct AccountNames {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for AccountNames {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountNames")
            .finish_non_exhaustive()
    }
}

impl AccountNames {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties the read model, to be rebuilt from the events.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn clear(&self) -> Result<(), Failure> {
        sqlx::query("truncate account_names")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the row of `stream` again from `events`, its events in the order they were kept,
    /// projected as they were when they were appended. Every event that names an account, and the
    /// one that forgets it, is in that account's own stream, so which stream is handed over first
    /// changes nothing.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            self.project_one(stream, event).await?;
        }
        Ok(())
    }

    // Keeps the table in step with `event`. Safe to run twice when an account's events are given
    // again in the order they were kept: a name written again is the name written, and a forgetting
    // deletes nothing the second time.
    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        let (name, occurred_at) = match event {
            Event::AccountBroughtOver(named) => (&named.name, &named.occurred_at),
            Event::EmailAddressConfirmed(named) => (&named.name, &named.occurred_at),
            Event::NameChanged(named) => (&named.name, &named.occurred_at),
            Event::AccountForgotten(_) => {
                sqlx::query("delete from account_names where account_id = $1")
                    .bind(stream)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        // Never later than now, as a read model's moments never are, since an event can say
        // anything.
        let at = ReadOnlyDate::from_iso_string(occurred_at)
            .map_err(as_refusal)?
            .to_millis();
        sqlx::query(
            "insert into account_names (account_id, name, changed_at)
             values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
             on conflict (account_id)
             do update set name = excluded.name, changed_at = excluded.changed_at",
        )
        .bind(stream)
        .bind(name)
        .bind(at)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for AccountNames {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        for event in events {
            self.project_one(stream, event).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl Asked for AccountNames {
    /// What each of `accounts` is called, by the account's id.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, accounts: &[String]) -> Result<HashMap<String, String>, Failure> {
        let found: Vec<(String, String)> = sqlx::query_as(
            "select account_id, name from account_names where account_id = any($1::text[])",
        )
        .bind(accounts)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(found.into_iter().collect())
    }
}
