//! The record of emails written, kept in Postgres in the transaction of the request that wrote each.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

// Whom, as the table names them: an account by its id, and an address with no account by the keyed
// hash of it, never the address itself.
fn named(whom: &WrittenTo) -> String {
    match whom {
        WrittenTo::Account(account) => format!("account:{account}"),
        WrittenTo::EmailAddressHash(hash) => format!("address:{hash}"),
        WrittenTo::EmergencyAccessBy(account) => format!("emergency-access:{account}"),
        WrittenTo::AdministratorAbout(about) => format!("administrator:{about}"),
    }
}

/// The record, on the connection of the request being served.
#[derive(Debug)]
pub struct PostgresEmailsWritten {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresEmailsWritten {
    /// The record over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl EmailsWritten for PostgresEmailsWritten {
    /// Records that an email of `kind` was written to `whom` at `at`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn record(&self, whom: &WrittenTo, kind: &str, at: ReadOnlyDate) -> Result<(), Failure> {
        sqlx::query("insert into emails_written (written_to, kind, written_at) values ($1, $2, to_timestamp($3 / 1000.0))")
            .bind(named(whom))
            .bind(kind)
            .bind(at.to_millis())
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    // Locked by whom it counts for, for the rest of the request, so that a second request counting
    // for the same whoever waits until the first has written, and counts what it wrote. Asked first
    // and written after without it, both would find room for one more.
    /// How many emails were written to `whom` after `since`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn count_since(&self, whom: &WrittenTo, since: ReadOnlyDate) -> Result<u64, Failure> {
        let named = named(whom);
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("emails_written:{named}"))
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        let written: i64 = sqlx::query_scalar(
            "select count(*) from emails_written where written_to = $1 and written_at > to_timestamp($2 / 1000.0)",
        )
        .bind(named)
        .bind(since.to_millis())
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        Ok(u64::try_from(written)?)
    }

    /// When the latest email to `whom` was written, where one was.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn latest_at(&self, whom: &WrittenTo) -> Result<Option<ReadOnlyDate>, Failure> {
        let latest: Option<i64> = sqlx::query_scalar(
            "select (extract(epoch from max(written_at)) * 1000)::bigint from emails_written where written_to = $1",
        )
        .bind(named(whom))
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        Ok(latest.and_then(|milliseconds| ReadOnlyDate::from_millis(milliseconds).ok()))
    }
}
