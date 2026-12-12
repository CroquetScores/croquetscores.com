//! Accounts by the keys that work, for an app's request to be known by the key it sends. Nothing can
//! replay every account's events to find out, so this keeps the answer as keys are made and revoked,
//! their limits changed, and accounts forgotten, and with it what the request is let in on: what the
//! key may do, the tournament it is limited to, and its limits.
//!
//! It holds the hash of each key, which the event holds too, and never a key.
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::accounts::api_key_operations::{
    ApiKeyFound, FindsApiKeys,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::events::{Event, Number};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct AccountsByApiKey {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for AccountsByApiKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountsByApiKey")
            .finish_non_exhaustive()
    }
}

// When an event happened, as its moment is kept.
fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

// A limit as the table keeps one, which is a whole number that fits its column. The account accepts
// any whole limit above none, and one past what the column holds fails the request here, as it does
// on the TypeScript site, whose table and rule these are.
fn whole(number: &Number) -> Result<i64, Failure> {
    number
        .as_i64()
        .ok_or_else(|| format!("A key's limit is not a whole number: {number}").into())
}

impl AccountsByApiKey {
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
        sqlx::query("truncate accounts_by_api_key")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept,
    /// projected as they were when they were appended. A key's making, its revoking and its
    /// account's forgetting are all in that account's own stream, so which stream is handed over
    /// first changes nothing.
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
    // again in the order they were kept, which is how rebuilding and the projecting store hand them
    // over: a key made and projected again writes the row it wrote, and one revoked or forgotten
    // deletes nothing the second time. Not safe for a key's making to be given again after its
    // revoking or its account's forgetting without those following, since nothing is kept of a
    // deleted row to say the key was ever revoked; nothing hands events over that way.
    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        match event {
            Event::ApiKeyCreated(made) => {
                // A scope the code does not know is refused here as the account refuses it, rather
                // than kept as something the key may do: a key let in on a guess at its scope is
                // worse than an append that fails.
                let scope = ApiKeyScope::from_str(&made.scope).map_err(as_refusal)?;
                sqlx::query(
                    "insert into accounts_by_api_key
                       (key_hash, key_id, account_id, may_write, tournament,
                        per_minute, per_day, changed_at)
                     values ($1, $2, $3, $4, $5, $6, $7, least(to_timestamp($8 / 1000.0), now()))
                     on conflict (key_hash) do nothing",
                )
                .bind(&made.key_hash)
                .bind(&made.key_id)
                .bind(stream)
                .bind(scope.may_write())
                .bind(made.tournament.as_deref())
                .bind(whole(&made.per_minute)?)
                .bind(whole(&made.per_day)?)
                .bind(millis_of(&made.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            Event::ApiKeyLimitsChanged(changed) => {
                // A revoked key has no row, so there is nothing to change and nothing to bring back.
                sqlx::query(
                    "update accounts_by_api_key
                        set per_minute = $2, per_day = $3,
                            changed_at = least(to_timestamp($4 / 1000.0), now())
                      where key_id = $1",
                )
                .bind(&changed.key_id)
                .bind(whole(&changed.per_minute)?)
                .bind(whole(&changed.per_day)?)
                .bind(millis_of(&changed.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            Event::ApiKeyRevoked(revoked) => {
                sqlx::query("delete from accounts_by_api_key where key_id = $1")
                    .bind(&revoked.key_id)
                    .execute(connection.get())
                    .await?;
            }
            Event::AccountForgotten(_) => {
                sqlx::query("delete from accounts_by_api_key where account_id = $1")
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
impl Projection<Event> for AccountsByApiKey {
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
impl FindsApiKeys for AccountsByApiKey {
    /// The key whose hash is `hash`, where it is one that works: made, not revoked, and of an
    /// account not forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn find_by_hash(&self, hash: &str) -> Result<Option<ApiKeyFound>, Failure> {
        let row = sqlx::query(
            "select account_id, key_id, may_write, tournament, per_minute, per_day
               from accounts_by_api_key
              where key_hash = $1",
        )
        .bind(hash)
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        row.map(|row| {
            let account: String = row.get("account_id");
            Ok(ApiKeyFound {
                account: AccountId::from_str(&account).map_err(as_refusal)?,
                key_id: row.get("key_id"),
                may_write: row.get("may_write"),
                tournament: row.get("tournament"),
                per_minute: i64::from(row.get::<i32, _>("per_minute")),
                per_day: i64::from(row.get::<i32, _>("per_day")),
            })
        })
        .transpose()
    }

    /// The account the key `key_id` belongs to, where it is one that works: what the keys of
    /// accounts other than the one asking are found by, since an administrator changing a key's
    /// limits names the key and not its account.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn account_of(&self, key_id: &str) -> Result<Option<AccountId>, Failure> {
        let account: Option<String> =
            sqlx::query_scalar("select account_id from accounts_by_api_key where key_id = $1")
                .bind(key_id)
                .fetch_optional(self.unit_of_work.connection()?.get())
                .await?;
        account
            .map(|account| {
                AccountId::from_str(&account).map_err(|failure| as_refusal(failure).into())
            })
            .transpose()
    }

    /// Every key that works, as its account and its id, in no order: what an administrator listing
    /// the keys of every account starts from.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn all(&self) -> Result<Vec<(AccountId, String)>, Failure> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("select account_id, key_id from accounts_by_api_key")
                .fetch_all(self.unit_of_work.connection()?.get())
                .await?;
        rows.into_iter()
            .map(|(account, key_id)| {
                Ok((AccountId::from_str(&account).map_err(as_refusal)?, key_id))
            })
            .collect()
    }
}
