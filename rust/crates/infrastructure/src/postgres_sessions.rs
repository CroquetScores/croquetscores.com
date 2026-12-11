//! Sessions in Postgres: a row for each, against a hash of the id its browser holds, in the table
//! the first migration made, which the TypeScript site keeps them in too.
//!
//! The hash is a plain SHA-256, unkeyed. An id is 32 random bytes, so there is nothing to guess at
//! by hashing candidates the way there is with an email address; the hash is here so that a stolen
//! table holds nothing that can be sent back as a cookie. It is written as the TypeScript site
//! writes it, in base64 for URLs without padding, so that a session either site started is one the
//! other can read.
//!
//! A session lasts 90 days from its last use. Its last use is written at most once an hour, so that
//! reading a page is a read and not a write: the 90 days are counted from within an hour of the last
//! visit, which is as exact as this needs to be.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::sessions::Sessions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use sha2::{Digest, Sha256};

use crate::unit_of_work::UnitOfWork;

/// How long a session lasts from its last use, in milliseconds.
const LASTS: i64 = 90 * 24 * 60 * 60 * 1000;

/// How often a session's last use is written down, in milliseconds.
const WRITE_LAST_USE_EVERY: i64 = 60 * 60 * 1000;

/// What is kept of the id `id`, in place of the id.
#[must_use]
pub fn hash_of(id: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(id.as_bytes()))
}

/// The sessions, in the table the first migration made.
#[derive(Debug)]
pub struct PostgresSessions {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresSessions {
    /// The sessions, on the connection of the request `unit_of_work` is serving.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl Sessions for PostgresSessions {
    /// A new session for `account`, started at `at`, answered with the id its browser is to hold.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn start(&self, account: &AccountId, at: ReadOnlyDate) -> Result<String, Failure> {
        // 32 bytes from the system's own source: enough that nobody guesses one, and nothing about
        // the account or the moment in it.
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes)
            .map_err(|failure| format!("no randomness to be had: {failure}"))?;
        let id = URL_SAFE_NO_PAD.encode(bytes);
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query(
            "insert into sessions (id_hash, account_id, started_at, last_used_at)
               values ($1, $2, to_timestamp($3 / 1000.0), to_timestamp($3 / 1000.0))",
        )
        .bind(hash_of(&id))
        .bind(account.value())
        .bind(at.to_millis())
        .execute(connection.get())
        .await?;
        Ok(id)
    }

    /// Unused for 90 days is over, and used a moment less is not, as the TypeScript site counts
    /// them: a session is found only where its last use is after 90 days before `at`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn reader_of(&self, id: &str, at: ReadOnlyDate) -> Result<Option<AccountId>, Failure> {
        let at = at.to_millis();
        let hash = hash_of(id);
        let mut connection = self.unit_of_work.connection()?;
        let found: Option<(String, i64)> = sqlx::query_as(
            "select account_id, (extract(epoch from last_used_at) * 1000)::bigint
               from sessions
              where id_hash = $1 and last_used_at > to_timestamp($2 / 1000.0)",
        )
        .bind(&hash)
        .bind(at - LASTS)
        .fetch_optional(connection.get())
        .await?;
        let Some((account, last_used)) = found else {
            return Ok(None);
        };
        if at - last_used >= WRITE_LAST_USE_EVERY {
            sqlx::query(
                "update sessions set last_used_at = to_timestamp($2 / 1000.0) where id_hash = $1",
            )
            .bind(&hash)
            .bind(at)
            .execute(connection.get())
            .await?;
        }
        Ok(Some(AccountId::from_str(&account).map_err(as_refusal)?))
    }

    // Deleted rather than marked: a row nobody can use again is a row worth nothing, and a copy of
    // the cookie taken beforehand stops working with it.
    /// Ends the session `id` names, if any.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn end(&self, id: &str) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("delete from sessions where id_hash = $1")
            .bind(hash_of(id))
            .execute(connection.get())
            .await?;
        Ok(())
    }

    /// Ends every session `account` has, on every browser it is signed in on.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn end_every_one_for(&self, account: &AccountId) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("delete from sessions where account_id = $1")
            .bind(account.value())
            .execute(connection.get())
            .await?;
        Ok(())
    }
}
