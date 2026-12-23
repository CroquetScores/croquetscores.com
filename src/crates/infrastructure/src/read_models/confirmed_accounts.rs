//! The accounts somebody has shown are theirs, and whether each has a password
//! (`read_models/confirmed_accounts.feature`), kept as an account is confirmed or brought over and as it is
//! given a password, and taken away when it is forgotten. Only that there is a password is kept, and
//! never its hash.
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::operations::accounts::signing_in::signed_in_account::{
    AccountSignedInTo, ConfirmedAccounts as Asked,
};
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::database::unit_of_work::UnitOfWork;

/// The read model.
pub struct ConfirmedAccounts {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for ConfirmedAccounts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfirmedAccounts")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_str(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

impl ConfirmedAccounts {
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
    pub async fn clear(&self) -> Result<(), Failure> {
        self.unit_of_work
            .write("truncate confirmed_accounts", &[])
            .await?;
        Ok(())
    }

    /// Makes the row of `stream` again from `events`, its events in the order they were kept,
    /// projected as they were when they were appended. Everything the row says is in that account's
    /// own stream, so which stream is handed over first changes nothing.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            self.project_one(stream, event).await?;
        }
        Ok(())
    }

    // Keeps the table in step with `event`. Safe to run twice: nothing takes a password away but
    // forgetting the account, so a row that says there is one is left as it is, its moment with it.
    // A password hashed again is not here, since only one the account already has is.
    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        match event {
            Event::AccountBroughtOver(brought) => {
                self.confirmed(stream, true, &brought.occurred_at).await
            }
            Event::EmailAddressConfirmed(confirmed) => {
                let has_password = confirmed.password_hash.is_some();
                self.confirmed(stream, has_password, &confirmed.occurred_at)
                    .await
            }
            Event::PasswordSet(set) => self.given_a_password(stream, &set.occurred_at).await,
            Event::AccountForgotten(_) => {
                self.unit_of_work
                    .write(
                        "delete from confirmed_accounts where account_id = $1",
                        &[stream.into()],
                    )
                    .await?;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    // Never later than now, here and below, as a read model's moments never are, since an event can
    // say anything.
    async fn confirmed(
        &self,
        stream: &str,
        has_password: bool,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "insert into confirmed_accounts (account_id, has_password, changed_at)
             values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
             on conflict (account_id)
             do update set has_password = true, changed_at = excluded.changed_at
              where excluded.has_password and not confirmed_accounts.has_password",
                &[
                    stream.into(),
                    has_password.into(),
                    millis_of(occurred_at)?.into(),
                ],
            )
            .await?;
        Ok(())
    }

    async fn given_a_password(&self, stream: &str, occurred_at: &str) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "update confirmed_accounts
                set has_password = true,
                    changed_at = least(to_timestamp($2 / 1000.0), now())
              where account_id = $1 and not has_password",
                &[stream.into(), millis_of(occurred_at)?.into()],
            )
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for ConfirmedAccounts {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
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
impl Asked for ConfirmedAccounts {
    // The role is asked of the accounts by role rather than kept here as well, so that it is in one
    // place, and in one statement, since this is asked on every page.
    /// What is known of `account`, or nothing where it is not confirmed or is forgotten.
    async fn of(&self, account: &AccountId) -> Result<Option<AccountSignedInTo>, Failure> {
        let found: Option<(bool, bool)> = sqlx::query_as(
            "select c.has_password,
                    exists (select 1 from accounts_by_role r
                             where r.role = $2 and r.account_id = c.account_id)
               from confirmed_accounts c
              where c.account_id = $1",
        )
        .bind(account.value())
        .bind(Role::Administrator.written())
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        Ok(
            found.map(|(has_password, is_administrator)| AccountSignedInTo {
                has_password,
                is_administrator,
            }),
        )
    }
}
