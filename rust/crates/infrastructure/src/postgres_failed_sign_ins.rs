//! The attempts at signing in that failed, in Postgres, as `PostgresFailedSignIns.ts` keeps them for
//! the TypeScript site (failed_sign_ins.feature).
//!
//! An attempt is written down as it is made, under a lock held by the email address and by the
//! address it came from, and forgotten again when it turns out to have worked. That is what makes
//! the limit hold against somebody sending their guesses all at once: counting after the password
//! had been checked would have every one of them count before any had been written.
//!
//! Nothing is deleted here but an attempt that worked. A row is small, and what keeps the table
//! from growing without end is a maintenance task rather than the page that writes them: a delete
//! on every signing in would make the common case pay for the rare one.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failed_sign_ins::{FailedSignIns, MostAnHour, SignInAttempt};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// How far back an attempt is counted, in milliseconds.
const AN_HOUR: i64 = 60 * 60 * 1000;

/// The attempts, in the table the first migration made.
#[derive(Debug)]
pub struct PostgresFailedSignIns {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresFailedSignIns {
    /// The attempts, on the connection of the request `unit_of_work` is serving.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl FailedSignIns for PostgresFailedSignIns {
    /// Counted after the last hour began, not from it: an attempt made exactly an hour before is
    /// already out of it.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn attempt(
        &self,
        email_address: &str,
        ip_address: &str,
        at: ReadOnlyDate,
        most_an_hour: MostAnHour,
    ) -> Result<SignInAttempt, Failure> {
        let at = at.to_millis();
        let mut connection = self.unit_of_work.connection()?;
        // Both locks, always in this order, so that two attempts sharing one of the two cannot each
        // hold what the other is waiting for. They are the transaction's, so they are let go when
        // it ends and cannot be left held. An advisory lock rather than rows locked for update,
        // because the rows that matter most are the ones not there yet.
        for name in [
            format!("failed_sign_ins:email_address:{email_address}"),
            format!("failed_sign_ins:ip_address:{ip_address}"),
        ] {
            sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(name)
                .execute(connection.get())
                .await?;
        }
        let (by_email_address, by_ip_address): (i64, i64) = sqlx::query_as(
            "select
               count(*) filter (where email_address = $1),
               count(*) filter (where ip_address = $2)
             from failed_sign_ins
            where failed_at > to_timestamp($3 / 1000.0)
              and (email_address = $1 or ip_address = $2)",
        )
        .bind(email_address)
        .bind(ip_address)
        .bind(at - AN_HOUR)
        .fetch_one(connection.get())
        .await?;
        if by_email_address >= i64::from(most_an_hour.by_email_address)
            || by_ip_address >= i64::from(most_an_hour.by_ip_address)
        {
            return Ok(SignInAttempt::Held);
        }
        // The id is a bigint, and is handed back as text, as the TypeScript record hands it back,
        // since it is only ever given back to be forgotten.
        let written: String = sqlx::query_scalar(
            "insert into failed_sign_ins (email_address, ip_address, failed_at)
               values ($1, $2, to_timestamp($3 / 1000.0))
               returning id::text",
        )
        .bind(email_address)
        .bind(ip_address)
        .bind(at)
        .fetch_one(connection.get())
        .await?;
        Ok(SignInAttempt::Written(written))
    }

    /// That the attempt written down as `written` worked, so it counts for nothing.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn it_worked(&self, written: &str) -> Result<(), Failure> {
        // What was never an id written here forgets nothing, rather than failing on the way in.
        let Ok(id) = written.parse::<i64>() else {
            return Ok(());
        };
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("delete from failed_sign_ins where id = $1")
            .bind(id)
            .execute(connection.get())
            .await?;
        Ok(())
    }
}
