//! Accounts by the Google account linked to them, for signing in with Google to find the account a
//! Google account signs in to. Nothing can replay every account's events to find out, so this keeps
//! the answer as Google accounts are linked and accounts forgotten.
//!
//! It holds a keyed hash of each subject, never the subject, made with the key email addresses are
//! hashed with and a prefix of its own, so that no subject hashes to the same as any address. The
//! hash is made here rather than carried in the event, as an address's is: nothing needs to find a
//! forgotten account's Google account, so nothing needs its hash once its subject can no longer be
//! read. A forgotten account's row is deleted, which frees its Google account to be linked to
//! another. A Google account is linked to one account at a time, and linking it to a second is
//! refused here, where the table would otherwise break its own key and fail the whole request with
//! it.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::accounts::sign_in_with_google::AccountsByGoogleAccount as Finding;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct AccountsByGoogleAccount {
    unit_of_work: Arc<UnitOfWork>,
    key: String,
}

impl std::fmt::Debug for AccountsByGoogleAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountsByGoogleAccount")
            .finish_non_exhaustive()
    }
}

impl AccountsByGoogleAccount {
    /// The read model over `unit_of_work`, hashing subjects with `key`, the key email addresses are
    /// hashed with.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>, key: &str) -> Self {
        Self {
            unit_of_work,
            key: key.to_owned(),
        }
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
        sqlx::query("truncate accounts_by_google_account")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept,
    /// projected as they were when they were appended. A linking and the forgetting of its account
    /// are both in the account's own stream, so which stream is handed over first changes nothing.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and an
    /// HMAC takes a key of any length.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            self.project_one(stream, event).await?;
        }
        Ok(())
    }

    async fn project_one(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        match event {
            Event::GoogleAccountLinked(said) => {
                // Never later than now, as a read model's moments never are, since an event can
                // say anything.
                let at = ReadOnlyDate::from_iso_string(&said.occurred_at)
                    .map_err(as_refusal)?
                    .to_millis();
                let hash = self.hash(&said.subject);
                // Nothing written where either key is taken already, so that the transaction
                // carries on, and what holds it is asked after: this account again is a linking
                // projected twice, and any other is refused.
                let mut connection = self.unit_of_work.connection()?;
                sqlx::query(
                    "insert into accounts_by_google_account (account_id, subject_hash, changed_at)
                     values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
                     on conflict do nothing",
                )
                .bind(stream)
                .bind(&hash)
                .bind(at)
                .execute(connection.get())
                .await?;
                let holder: Option<String> = sqlx::query_scalar(
                    "select account_id from accounts_by_google_account where subject_hash = $1",
                )
                .bind(&hash)
                .fetch_optional(connection.get())
                .await?;
                if holder.as_deref() != Some(stream) {
                    return Err(Box::new(Refused::new(
                        "AccountsByGoogleAccount.LinkedElsewhere",
                        "The Google account is linked to another account.",
                    )));
                }
            }
            Event::AccountForgotten(_) => {
                sqlx::query("delete from accounts_by_google_account where account_id = $1")
                    .bind(stream)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    fn hash(&self, subject: &str) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(self.key.as_bytes())
            .expect("an HMAC takes any key");
        mac.update(format!("google-subject:{subject}").as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}

#[async_trait]
impl Projection<Event> for AccountsByGoogleAccount {
    // Safe to run twice: a linking projected again finds its own row, and a forgetting deletes
    // nothing the second time.
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and an
    /// HMAC takes a key of any length.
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
impl Finding for AccountsByGoogleAccount {
    /// The account the Google account `subject` is linked to, where it is linked to one.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and an
    /// HMAC takes a key of any length.
    async fn find(&self, subject: &str) -> Result<Option<AccountId>, Failure> {
        let row = sqlx::query(
            "select account_id from accounts_by_google_account where subject_hash = $1",
        )
        .bind(self.hash(subject))
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        row.map(|row| {
            let written: String = row.try_get("account_id")?;
            Ok(AccountId::from_str(&written).map_err(as_refusal)?)
        })
        .transpose()
    }
}
