//! The accounts holding each role, for listing who holds one and for taking the Administrator role
//! without leaving the site with none: nothing can replay every account's events to find out, so
//! this keeps the answer as roles are given and taken, and as accounts are forgotten, which takes
//! every role they held.
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::accounts::role_operations::AccountsByRole as Finding;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct AccountsByRole {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for AccountsByRole {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountsByRole")
            .finish_non_exhaustive()
    }
}

fn accounts(written: Vec<String>) -> Result<Vec<AccountId>, Failure> {
    written
        .iter()
        .map(|id| AccountId::from_str(id).map_err(|failure| as_refusal(failure).into()))
        .collect()
}

impl AccountsByRole {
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
        sqlx::query("truncate accounts_by_role")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept,
    /// projected as they were when they were appended. A role belongs to one account, and only that
    /// account's own events give it or take it, so which stream is handed over first changes
    /// nothing.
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

    // Keeps the table in step with `event`. Safe to run twice: a role given again writes the row it
    // wrote, and a role taken or an account forgotten deletes nothing the second time.
    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        match event {
            Event::RoleAdded(given) => {
                // Never later than now, as a read model's moments never are, since an event can say
                // anything.
                let at = ReadOnlyDate::from_iso_string(&given.occurred_at)
                    .map_err(as_refusal)?
                    .to_millis();
                sqlx::query(
                    "insert into accounts_by_role (account_id, role, changed_at)
                     values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
                     on conflict do nothing",
                )
                .bind(stream)
                .bind(&given.role)
                .bind(at)
                .execute(connection.get())
                .await?;
            }
            Event::RoleRemoved(taken) => {
                sqlx::query("delete from accounts_by_role where account_id = $1 and role = $2")
                    .bind(stream)
                    .bind(&taken.role)
                    .execute(connection.get())
                    .await?;
            }
            Event::AccountForgotten(_) => {
                sqlx::query("delete from accounts_by_role where account_id = $1")
                    .bind(stream)
                    .execute(connection.get())
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for AccountsByRole {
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
impl Finding for AccountsByRole {
    /// Every account holding `role`, in no order.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn holding(&self, role: Role) -> Result<Vec<AccountId>, Failure> {
        let written: Vec<String> =
            sqlx::query_scalar("select account_id from accounts_by_role where role = $1")
                .bind(role.written())
                .fetch_all(self.unit_of_work.connection()?.get())
                .await?;
        accounts(written)
    }

    // Locks the rows as they are read. Under read committed, a second request waiting on them reads
    // them again once the first is done, and finds any the first deleted gone. Locked in the order
    // of their ids, so that two requests take them in the same order and one waits for the other,
    // rather than each holding a row the other wants and both being stopped as a deadlock.
    /// Every account holding `role`, in no order, each held until the request is kept: whoever else
    /// takes hold of them waits until then, and finds them as this request left them.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn hold_every(&self, role: Role) -> Result<Vec<AccountId>, Failure> {
        let written: Vec<String> = sqlx::query_scalar(
            "select account_id from accounts_by_role where role = $1
             order by account_id
             for update",
        )
        .bind(role.written())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        accounts(written)
    }
}
