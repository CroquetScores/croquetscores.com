//! How often each IP address has asked for a way back in, in Postgres: written down as each asking
//! is made, under a lock held by the address, and answered with whether it was let through.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::password_reset_askings::PasswordResetAskings;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// How far back an asking is counted, in milliseconds.
const AN_HOUR: i64 = 60 * 60 * 1000;

/// The askings, in the table the first migration made.
#[derive(Debug)]
pub struct PostgresPasswordResetAskings {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresPasswordResetAskings {
    /// The askings, on the connection of the request `unit_of_work` is serving.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl PasswordResetAskings for PostgresPasswordResetAskings {
    /// Counted and written under one lock, so that a second asking from the address waits until
    /// the first is kept or given up and then counts it, rather than both counting before either
    /// is written and both finding room. Counted after the last hour began, not from it: an asking
    /// made exactly an hour before is already out of it.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn ask(&self, ip_address: &str, at: ReadOnlyDate, most: u32) -> Result<bool, Failure> {
        let at = at.to_millis();
        let mut connection = self.unit_of_work.connection()?;
        // The transaction's, so it is let go when the asking is kept or given up and cannot be left
        // held.
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("password_reset_askings:{ip_address}"))
            .execute(connection.get())
            .await?;
        let asked: i64 = sqlx::query_scalar(
            "select count(*) from password_reset_askings
              where ip_address = $1 and asked_at > to_timestamp($2 / 1000.0)",
        )
        .bind(ip_address)
        .bind(at - AN_HOUR)
        .fetch_one(connection.get())
        .await?;
        if asked >= i64::from(most) {
            return Ok(false);
        }
        sqlx::query(
            "insert into password_reset_askings (ip_address, asked_at)
               values ($1, to_timestamp($2 / 1000.0))",
        )
        .bind(ip_address)
        .bind(at)
        .execute(connection.get())
        .await?;
        Ok(true)
    }
}
