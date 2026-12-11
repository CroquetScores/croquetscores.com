//! The requests already carried out, kept in Postgres in the transaction of the request itself, so
//! that an id is remembered if and only if the work it names was kept.
//!
//! A request claims once, since it has one id. What a claim sweeps stays locked until the request is
//! kept, so a request that claimed twice could wait on another that is waiting on it, and Postgres
//! would end one of them with an error rather than an answer.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::handled_requests::HandledRequests;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::unit_of_work::UnitOfWork;

/// How long a claim is remembered, in milliseconds. Long enough to outlast the longest gap between a
/// request being sent and sent again, a button pressed twice in seconds, a page gone back to in
/// minutes, an app holding a request until it has a connection again for hours, and the same as the
/// life of the link registering emails, since a request arriving later than its link lasted is not
/// that request finishing.
const REMEMBERED_FOR: i64 = 24 * 60 * 60 * 1000;

/// How far ahead of the database's clock a request may say it was asked for, in milliseconds: the
/// clock it was stamped by is the web server's, which may run a little ahead of the database's
/// without anything being wrong.
const ALLOWED_AHEAD: i64 = 60 * 1000;

/// How far, in milliseconds, the clock stamping requests has been set ahead of the machine's on
/// purpose, read as each request claims, since it can be set again while the site runs. A clock set
/// behind is no distance: a request stamped earlier than now is not from a clock gone wrong, so
/// there is nothing to allow for.
pub type SetAhead = Arc<dyn Fn() -> i64 + Send + Sync>;

/// The handled requests, in the table the first migration made.
pub struct PostgresHandledRequests {
    unit_of_work: Arc<UnitOfWork>,
    set_ahead: SetAhead,
}

impl std::fmt::Debug for PostgresHandledRequests {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PostgresHandledRequests")
            .field("set_ahead", &(self.set_ahead)())
            .finish_non_exhaustive()
    }
}

impl PostgresHandledRequests {
    /// The handled requests, on the connection of the request `unit_of_work` is serving.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self::with_clock_set_ahead(unit_of_work, Arc::new(|| 0))
    }

    /// The handled requests, on the connection of the request `unit_of_work` is serving, for a site
    /// whose clock has been set `set_ahead` of the machine's on purpose, as a scenario sets it when
    /// it says time has passed. Now is the database's now moved on by as much, since the database's
    /// clock cannot be set, and a request stamped by the clock that was is not from a clock gone
    /// wrong. A clock set behind moves nothing, as [`SetAhead`] says.
    #[must_use]
    pub fn with_clock_set_ahead(unit_of_work: Arc<UnitOfWork>, set_ahead: SetAhead) -> Self {
        Self {
            unit_of_work,
            set_ahead,
        }
    }
}

#[async_trait]
impl HandledRequests for PostgresHandledRequests {
    /// Claiming is the insert: the primary key is what decides, so two requests with the same id
    /// sent at once cannot both be claimed, however they are interleaved. The second inserts nothing
    /// and is told so by the row count, rather than by asking first and inserting after, which would
    /// let both through between the asking and the inserting.
    ///
    /// What has gone stale is taken out first, by this request's own moment. First rather than
    /// after, because a stale claim of this very id has to be gone before the insert, or the insert
    /// would conflict with it and this request would be told it had already happened. Older than
    /// the window, and not as old as it: a claim made exactly that long ago is still remembered.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn claim(&self, request: &str, at: ReadOnlyDate) -> Result<bool, Failure> {
        let at = at.to_millis();
        let oldest = at - REMEMBERED_FOR;
        let mut connection = self.unit_of_work.connection()?;
        // The database's clock is the one that says when now is: nothing below the web layer reads a
        // clock of its own, and the database is where the claims are kept. Asked before anything is
        // forgotten, since forgetting by a moment from later would forget claims still meant.
        let now: i64 = sqlx::query_scalar("select (extract(epoch from now()) * 1000)::bigint")
            .fetch_one(connection.get())
            .await?;
        if at > now + (self.set_ahead)() + ALLOWED_AHEAD {
            return Err(Box::new(Refused::new(
                "HandledRequests.AskedInTheFuture",
                "A request was asked for later than now, so it cannot claim.",
            )));
        }
        // This id's own stale claim first, waiting on it if another request holds it, since the
        // insert below has to see it gone. Then the rest of what is stale, passing over whatever
        // another claim is sweeping: it is that claim's to take out, and waiting on it would hold
        // this command up for the whole of the other's. What this request sweeps stays locked until
        // it is kept, as the feature has it, so a request claiming one of those very ids again
        // waits on this one: a request a day late is rare, and waiting is the right answer for it.
        sqlx::query(
            "delete from handled_requests
              where request_id = $1 and handled_at < to_timestamp($2 / 1000.0)",
        )
        .bind(request)
        .bind(oldest)
        .execute(connection.get())
        .await?;
        sqlx::query(
            "delete from handled_requests
              where request_id in (
                select request_id from handled_requests
                 where handled_at < to_timestamp($1 / 1000.0)
                   for update skip locked)",
        )
        .bind(oldest)
        .execute(connection.get())
        .await?;
        let inserted = sqlx::query(
            "insert into handled_requests (request_id, handled_at)
               values ($1, to_timestamp($2 / 1000.0))
               on conflict (request_id) do nothing",
        )
        .bind(request)
        .bind(at)
        .execute(connection.get())
        .await?;
        Ok(inserted.rows_affected() == 1)
    }

    // Nothing is forgotten here, and nothing is written: asking is a read, and a read that tidied up
    // would make a page's every visit a write. What claiming would forget is passed over instead, by
    // the same boundary claiming uses. Asked inside a read-only transaction as often as inside a
    // command's, by a command that reads before it writes, which is one more reason it must not
    // write.
    /// Whether `request` has been carried out, without claiming it, as of `at`, when the asking
    /// request was asked for: a claim old enough that claiming would forget it has not been, so
    /// that asking and claiming agree.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn was_handled(&self, request: &str, at: ReadOnlyDate) -> Result<bool, Failure> {
        let oldest = at.to_millis() - REMEMBERED_FOR;
        let mut connection = self.unit_of_work.connection()?;
        let found = sqlx::query(
            "select 1 from handled_requests
              where request_id = $1 and handled_at >= to_timestamp($2 / 1000.0)",
        )
        .bind(request)
        .bind(oldest)
        .fetch_optional(connection.get())
        .await?;
        Ok(found.is_some())
    }
}
