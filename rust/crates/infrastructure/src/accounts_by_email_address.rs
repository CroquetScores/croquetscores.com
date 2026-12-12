//! Accounts by their email address, kept as a keyed hash of it and never as the address: what
//! registering asks whether an address already has an account, and signing in finds the account by.
//!
//! An address has one account at a time. Registering reserves the address in one step, so that two
//! registrations of one address sent at once make one account. A forgotten account keeps its row and
//! no address, so it is never found again and its address can be registered afresh. A moved account
//! is found by its new address, and its old one is free.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

fn is_the_address_taken(failure: &sqlx::Error) -> bool {
    failure.as_database_error().is_some_and(|database| {
        database.code().as_deref() == Some("23505")
            && database.constraint() == Some("one_account_per_email_address")
    })
}

fn taken(failure: sqlx::Error) -> Failure {
    if is_the_address_taken(&failure) {
        Box::new(Refused::new(
            "AccountsByEmailAddress.AddressTaken",
            "The email address already has an account.",
        ))
    } else {
        Box::new(failure)
    }
}

// When an event happened, as its moment is kept: never later than now, as a read model's moments
// never are, since an event can say anything.
fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

fn account_of(written: &str) -> Result<AccountId, Failure> {
    Ok(AccountId::from_str(written).map_err(as_refusal)?)
}

/// The read model.
pub struct AccountsByEmailAddress {
    unit_of_work: Arc<UnitOfWork>,
    hasher: Arc<dyn EmailAddressHasher>,
}

impl std::fmt::Debug for AccountsByEmailAddress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountsByEmailAddress")
            .finish_non_exhaustive()
    }
}

impl AccountsByEmailAddress {
    /// The read model, hashing addresses with `hasher`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>, hasher: Arc<dyn EmailAddressHasher>) -> Self {
        Self {
            unit_of_work,
            hasher,
        }
    }

    /// Reserves `address` for `account`, unless another account holds it, and says which account
    /// does: `account`, where it was free. One step, so that two reservations of one address at
    /// once give it to one of them.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn reserve(
        &self,
        address: &EmailAddress,
        account: &AccountId,
    ) -> Result<AccountId, Failure> {
        let holder: String = sqlx::query_scalar(
            "insert into accounts_by_email_address (account_id, email_address_hash)
             values ($1, $2)
             on conflict (email_address_hash)
               do update set email_address_hash = excluded.email_address_hash
             returning account_id",
        )
        .bind(account.value())
        .bind(self.hasher.hash(address))
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        account_of(&holder)
    }

    /// Holds `account`'s row until the request is kept, so that whatever else changes its address
    /// waits for this request.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn hold(&self, account: &AccountId) -> Result<(), Failure> {
        sqlx::query("select 1 from accounts_by_email_address where account_id = $1 for update")
            .bind(account.value())
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// The account `address` belongs to, where it is confirmed and not forgotten.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn find_confirmed(
        &self,
        address: &EmailAddress,
    ) -> Result<Option<AccountId>, Failure> {
        Ok(self
            .account_at(address)
            .await?
            .and_then(|(id, confirmed)| confirmed.then_some(id)))
    }

    /// The account `address` belongs to, where it has one.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        Ok(self.account_at(address).await?.map(|(id, _)| id))
    }

    async fn account_at(
        &self,
        address: &EmailAddress,
    ) -> Result<Option<(AccountId, bool)>, Failure> {
        let row = sqlx::query(
            "select account_id, confirmed from accounts_by_email_address where email_address_hash = $1",
        )
        .bind(self.hasher.hash(address))
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        row.map(|row| {
            Ok((
                account_of(&row.try_get::<String, _>("account_id")?)?,
                row.try_get("confirmed")?,
            ))
        })
        .transpose()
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
        sqlx::query("truncate accounts_by_email_address")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Writes the row of the account whose stream is `stream`, from every event in it. A row is
    /// written once for an account, whichever stream comes first, and holds the address the account
    /// is at now: its new one where it was moved, and none where it was forgotten. Needs no account's
    /// key, since the hash of an address is not sealed.
    ///
    /// # Errors
    ///
    /// The database's failure, or an event saying something that cannot be read.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        let mut forgotten = false;
        let mut confirmed = false;
        let mut moved_to: Option<&str> = None;
        let mut changed_at: Option<i64> = None;
        for event in events {
            match event {
                Event::AccountRegistered(said) => changed_at = Some(millis_of(&said.occurred_at)?),
                Event::AccountBroughtOver(said) => {
                    changed_at = Some(millis_of(&said.occurred_at)?);
                    confirmed = true;
                }
                Event::EmailAddressChanged(said) => {
                    changed_at = Some(millis_of(&said.occurred_at)?);
                    moved_to = Some(&said.email_address_hash);
                }
                Event::EmailAddressConfirmed(said) => {
                    changed_at = Some(millis_of(&said.occurred_at)?);
                    confirmed = true;
                }
                Event::AccountForgotten(said) => {
                    changed_at = Some(millis_of(&said.occurred_at)?);
                    forgotten = true;
                }
                _ => {}
            }
        }
        for event in events {
            let registered_hash = match event {
                Event::AccountRegistered(said) => &said.email_address_hash,
                Event::AccountBroughtOver(said) => &said.email_address_hash,
                _ => continue,
            };
            let hash = if forgotten {
                None
            } else {
                Some(moved_to.unwrap_or(registered_hash))
            };
            sqlx::query(
                "insert into accounts_by_email_address (account_id, email_address_hash, confirmed, changed_at)
                 values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
                 on conflict (account_id) do nothing",
            )
            .bind(stream)
            .bind(hash)
            .bind(confirmed)
            .bind(changed_at)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        }
        Ok(())
    }

    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        match event {
            Event::AccountRegistered(_) | Event::AccountBroughtOver(_) => {
                let (hash, occurred_at, brought_over) = match event {
                    Event::AccountRegistered(said) => {
                        (&said.email_address_hash, &said.occurred_at, false)
                    }
                    Event::AccountBroughtOver(said) => {
                        (&said.email_address_hash, &said.occurred_at, true)
                    }
                    _ => unreachable!("matched as one of the two above"),
                };
                sqlx::query(
                    "insert into accounts_by_email_address (account_id, email_address_hash, confirmed, changed_at)
                     values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
                     -- A row reserved before the event is projected has no moment yet, and the
                     -- event gives it its own.
                     -- An account brought over is confirmed, on a row reserved for it as on one of
                     -- its own.
                     on conflict (account_id) do update
                       set changed_at = coalesce(accounts_by_email_address.changed_at, excluded.changed_at),
                           confirmed = accounts_by_email_address.confirmed or excluded.confirmed",
                )
                .bind(stream)
                .bind(hash)
                .bind(brought_over)
                .bind(millis_of(occurred_at)?)
                .execute(connection.get())
                .await
                .map_err(taken)?;
            }
            Event::EmailAddressChanged(said) => {
                sqlx::query(
                    "update accounts_by_email_address
                        set email_address_hash = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
                      where account_id = $1",
                )
                .bind(stream)
                .bind(&said.email_address_hash)
                .bind(millis_of(&said.occurred_at)?)
                .execute(connection.get())
                .await
                .map_err(taken)?;
            }
            Event::EmailAddressConfirmed(said) => {
                sqlx::query(
                    "update accounts_by_email_address
                        set confirmed = true, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where account_id = $1",
                )
                .bind(stream)
                .bind(millis_of(&said.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            Event::AccountForgotten(said) => {
                sqlx::query(
                    "update accounts_by_email_address
                        set email_address_hash = null, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where account_id = $1",
                )
                .bind(stream)
                .bind(millis_of(&said.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for AccountsByEmailAddress {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and an
    /// event matched as an account registered or brought over is one of the two.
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
impl croquetscores_application::operations::accounts::accounts_by_address::ReservesAddress
    for AccountsByEmailAddress
{
    /// Reserves `address` for `account` unless another account holds it, and says which account
    /// does: `account`, where it was free.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn reserve(
        &self,
        address: &EmailAddress,
        account: &AccountId,
    ) -> Result<AccountId, Failure> {
        Self::reserve(self, address, account).await
    }
}

#[async_trait]
impl croquetscores_application::operations::accounts::accounts_by_address::FindsAccountByAddress
    for AccountsByEmailAddress
{
    /// The account `address` belongs to, where it has one: an account forgotten has none.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        Self::find(self, address).await
    }
}

#[async_trait]
impl croquetscores_application::operations::accounts::accounts_by_address::FindsConfirmedAccountByAddress
    for AccountsByEmailAddress
{
    /// The account `address` belongs to, where it is confirmed and not forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn find_confirmed(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        Self::find_confirmed(self, address).await
    }
}

#[async_trait]
impl croquetscores_application::operations::accounts::accounts_by_address::HoldsAccount
    for AccountsByEmailAddress
{
    /// Holds `account` until the request is kept, so that whatever else is done to it at once waits
    /// its turn.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn hold(&self, account: &AccountId) -> Result<(), Failure> {
        Self::hold(self, account).await
    }
}
