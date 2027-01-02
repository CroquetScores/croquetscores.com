//! The connection the request being served is running on, and the transaction around it. The event
//! store, a repository or a projection asks for the connection rather than being handed one, so
//! that everything one request touches is on the same connection and inside the same transaction.
//!
//! It lives here rather than in the application because nothing in the application or the domain has
//! any use for it: what asks is always an adapter, and what it gets back is a Postgres connection.
//!
//! The transaction belongs to the request and not to the unit of work, which is shared by every
//! request the site serves at once. It is held in a task-local slot, set for as long as the request
//! is being served and nowhere else: a field would be one transaction for every request in flight,
//! and each would end up writing inside another's. Since the request owns it, a request that is
//! dropped part way, timed out or cancelled or panicking, drops its transaction with it, which
//! rolls it back and gives the connection back.
//!
//! A piece of work may ask for its writes to be kept back and sent together, which is what makes
//! a rebuild of every read model something that finishes (`batching_connection.feature`). What is
//! kept back belongs to the request too, and is held beside its transaction.
//!
//! A command is given a transaction it writes in, by the transaction behaviour, and a query a
//! read-only one, by the read-only transaction behaviour, which joins a command already underway.
//! A command that runs its own transactions is given neither, and begins them through the
//! application's transactions, which this is too.
//!
//! Every request reaches the database through this, so it is the one place that sees them all, and
//! it is where a database that cannot be reached is said as that (`database_unavailable.feature`),
//! rather than left to be recognised by whatever a page happens to catch: refused with
//! `Database.Unreachable`, or with `Database.Busy` where it is there but every connection is in use.

use std::collections::BTreeSet;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_busy::{DATABASE_BUSY, PoolStanding};
use croquetscores_application::ports::database::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_application::ports::database::transactions::{Transactions, Work};
use croquetscores_domain::refused::Refused;
use sqlx::{
    AssertSqlSafe, ConnectOptions, Connection as _, PgConnection, PgPool, Postgres, Transaction,
};
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::database::batching_connection::{
    BatchingConnection, FailureOf, Value, is_kept_back, with_values_written,
};
use crate::database::unreachable::is_unreachable;

type Underway = Transaction<'static, Postgres>;

/// Work a request leaves until everything else it does is done, and has done once however many times
/// it is left: what is worked out of several changes, or holds a lock that others may wait for.
#[async_trait]
pub trait AtTheEnd: Send + Sync {
    /// Does what was left, in the request's own transaction, for everything it was `left` for.
    ///
    /// # Errors
    ///
    /// Whatever it fails with, which fails the request.
    async fn carry_out(&self, left: BTreeSet<String>) -> Result<(), Failure>;
}

// What a request being served holds: its transaction, the writes it has kept back, while it is
// batching, and the work it has left to its end, in the order it was first left.
struct Served {
    transaction: Underway,
    batching: Option<BatchingConnection>,
    at_the_end: Vec<(Arc<dyn AtTheEnd>, BTreeSet<String>)>,
}

type Slot = Arc<Mutex<Served>>;

tokio::task_local! {
    // The request the task is serving: which unit of work it is being served by, and its
    // transaction.
    static SERVING: (u64, Slot);
}

// What tells one unit of work from another, so that a request served by one is never handed the
// transaction of another's.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// The pool a request's connection is taken from.
#[derive(Debug)]
pub struct UnitOfWork {
    pool: PgPool,
    id: u64,
    // How many requests are waiting for a connection, which the pool does not say of itself and
    // whoever reads the log of a busy site is owed. Those waiting to begin a transaction here, which
    // is how every request reaches the database; what takes a connection straight from the pool
    // is not counted.
    waiting: AtomicU32,
    // What the database said when it was last asked whether it was there, and when.
    checked: tokio::sync::Mutex<Option<(Instant, Checked)>>,
}

// How long the database is given to say it is there, once a request has given up waiting for a
// connection.
const CHECK_WAIT: Duration = Duration::from_secs(2);

// What the database said when it was asked whether it was there: that it was, that it could not be
// reached, or something else, in its own words. Kept as words, since it is handed to every request
// that gave up before it was asked, and a failure is had once.
#[derive(Debug, Clone)]
enum Checked {
    There,
    Gone(String),
    Failed(String),
}

// A request counted among those waiting for a connection for as long as it is held, and no longer:
// a request dropped while it waits, its reader gone or its time up, is no longer waiting, and a
// count taken back only once the wait was over would keep it for good.
struct Waiting<'a>(&'a AtomicU32);

impl<'a> Waiting<'a> {
    fn on(waiting: &'a AtomicU32) -> Self {
        waiting.fetch_add(1, Ordering::SeqCst);
        Self(waiting)
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The connection of the request being served, held until it is let go.
pub struct Connection(OwnedMutexGuard<Served>);

impl std::fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Connection").finish_non_exhaustive()
    }
}

impl Connection {
    /// The connection itself, to run a query on.
    pub fn get(&mut self) -> &mut PgConnection {
        &mut self.0.transaction
    }
}

impl Served {
    // Sends what was kept back, where anything was.
    async fn send(&mut self) -> Result<(), Failure> {
        let Self {
            transaction,
            batching: Some(batching),
            ..
        } = self
        else {
            return Ok(());
        };
        batching.flush(transaction).await
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

// A failure kept as the cause of the refusal that says what it was, so that the log can say both.
// A failure is boxed, and a box of one is not itself a failure a refusal can be caused by.
#[derive(Debug)]
struct CausedBy(Failure);

impl std::fmt::Display for CausedBy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for CausedBy {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}

// `failure` said as the database being out of reach, unless it already says so.
fn unreachable(failure: Failure) -> Failure {
    if failure
        .downcast_ref::<Refused>()
        .is_some_and(|refused| refused.code() == DATABASE_UNREACHABLE)
    {
        return failure;
    }
    Box::new(Refused::because(
        DATABASE_UNREACHABLE,
        "The database could not be reached.",
        CausedBy(failure),
    ))
}

impl UnitOfWork {
    /// A unit of work that takes its connections from `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            waiting: AtomicU32::new(0),
            checked: tokio::sync::Mutex::new(None),
        }
    }

    // A transaction begun by `begin`, or as the pool begins one where there is none, from a
    // connection the pool gives out.
    async fn begun(&self, begin: Option<&'static str>) -> Result<Underway, Failure> {
        let outcome = {
            let _waiting = Waiting::on(&self.waiting);
            match begin {
                Some(statement) => self.pool.begin_with(statement).await,
                None => self.pool.begin().await,
            }
        };
        // Once this request has stopped waiting, so that what is said waiting is the others.
        match outcome {
            Ok(transaction) => Ok(transaction),
            Err(failure) => Err(self.connection_failed(failure).await),
        }
    }

    // A connection that could not be had, or a transaction that could not be begun on one. It is
    // the database being out of reach unless the pool simply had none free: a pool whose every
    // connection is in use gives up waiting for one exactly as one that cannot connect does, and is
    // the site being busy, not the database being gone. It is said as that, with how the pool
    // stood, rather than left to be logged as a fault in the site: a program that scans the public
    // pages once made a hundred of them look like one.
    //
    // That count is not enough here: a pool counts the connections it is still trying to open
    // among those it holds, so one that looks full may be one whose every connection is a try at a
    // database that is not there, and an outage under load would be called a busy site and never
    // told to the administrator; and a pool can let one go between the giving up and the counting.
    // So the database itself is asked whether it is there.
    async fn connection_failed(&self, failure: sqlx::Error) -> Failure {
        if !matches!(failure, sqlx::Error::PoolTimedOut) {
            let failure: Failure = Box::new(failure);
            return if is_unreachable(&*failure) {
                unreachable(failure)
            } else {
                failure
            };
        }
        // How the pool stood when the request gave up, before anything else is asked of it.
        let gave_up = Instant::now();
        let standing = PoolStanding {
            connections: self.pool.size(),
            free: u32::try_from(self.pool.num_idle()).unwrap_or(u32::MAX),
            waiting: self.waiting.load(Ordering::SeqCst),
        };
        let checked = self.database_checked(gave_up).await;
        match &checked {
            Checked::There => Box::new(Refused::because(
                DATABASE_BUSY,
                "Every connection to the database was in use.",
                standing,
            )),
            Checked::Gone(said) | Checked::Failed(said) => {
                let failure: Failure = format!(
                    "No connection to the database was free, and the database, asked whether it was there, said: {said}"
                )
                .into();
                if matches!(checked, Checked::Gone(_)) {
                    unreachable(failure)
                } else {
                    failure
                }
            }
        }
    }

    // Whether the database is there, asked once for every request that gave up at `gave_up` or
    // before: the requests that give up together are a hundred where the site is busy, and a
    // hundred connections of their own would be the load made worse, or refused for being too
    // many. Whichever comes first asks, and the rest wait for its answer and take it.
    async fn database_checked(&self, gave_up: Instant) -> Checked {
        let mut last = self.checked.lock().await;
        if let Some((at, checked)) = &*last
            && *at >= gave_up
        {
            return checked.clone();
        }
        let checked = self.check_the_database().await;
        *last = Some((Instant::now(), checked.clone()));
        checked
    }

    // Asked on a connection of its own, outside the pool and so not waiting behind what the pool
    // holds, and let go of at once. Given a little time and no more, for the connecting and the
    // letting go alike, since every request that gave up waits on the answer, the request has
    // already waited as long as the pool lets it, and a database that will not answer in that
    // little is not one a request can use.
    async fn check_the_database(&self) -> Checked {
        let options = self.pool.connect_options();
        let wait = CHECK_WAIT.min(self.pool.options().get_acquire_timeout());
        let checked = tokio::time::timeout(wait, async {
            let connection = options.connect().await?;
            let _ = connection.close().await;
            Ok::<(), sqlx::Error>(())
        })
        .await;
        let failure = match checked {
            Ok(Ok(())) => return Checked::There,
            Ok(Err(failure)) => failure,
            Err(_) => return Checked::Gone("The database did not answer in time.".to_owned()),
        };
        // Only what is the database being out of reach is said as that. Anything else, a password
        // it no longer takes, is a fault in how the site is set up, and trying again will not mend
        // it.
        if is_unreachable(&failure) {
            Checked::Gone(failure.to_string())
        } else {
            Checked::Failed(failure.to_string())
        }
    }

    // The slot of the request this unit of work is serving on this task, if it is serving one.
    fn serving(&self) -> Option<Slot> {
        SERVING
            .try_with(|(id, slot)| (*id == self.id).then(|| Arc::clone(slot)))
            .ok()
            .flatten()
    }

    /// The connection the request being served is running on. Let go of before asking again: a
    /// connection runs one thing at a time, so what a request asks of the database it asks one
    /// thing after another, and never two at once, as joining two loads would.
    ///
    /// # Errors
    ///
    /// `UnitOfWork.NothingUnderway` where no request is being served, rather than a connection
    /// nobody is going to commit or give back. `UnitOfWork.ConnectionInUse` where the request
    /// already holds it, since waiting for itself to let go would wait for ever.
    /// `UnitOfWork.WritesKeptBack` where the work is batching and has writes that are not sent yet:
    /// what is asked on the connection would not find them, and sending them needs a wait this
    /// cannot make, so work that reads while it batches asks `connection_after_sending` instead.
    pub fn connection(&self) -> Result<Connection, Failure> {
        let held = self.held()?;
        if held
            .batching
            .as_ref()
            .is_some_and(|batching| !batching.is_empty())
        {
            return Err(refused(
                "UnitOfWork.WritesKeptBack",
                "The request asked for its connection while writes it had made were still kept back.",
            ));
        }
        Ok(Connection(held))
    }

    /// The connection the request being served is running on, once the writes it has kept back have
    /// been sent, so that what is asked on it finds what was written before it.
    ///
    /// # Errors
    ///
    /// As `connection` refuses, but for writes kept back, which are sent; and whatever sending them
    /// fails with.
    pub async fn connection_after_sending(&self) -> Result<Connection, Failure> {
        let mut held = self.held()?;
        held.send().await?;
        Ok(Connection(held))
    }

    // What the request being served holds, held until it is let go.
    fn held(&self) -> Result<OwnedMutexGuard<Served>, Failure> {
        // The slot holds the transaction for as long as the request is being served: it is taken
        // out only once the request's scope is over, when nothing can ask here any more.
        let slot = self.serving().ok_or_else(|| {
            refused(
                "UnitOfWork.NothingUnderway",
                "Nothing is being served, so there is no connection to give out.",
            )
        })?;
        slot.try_lock_owned().map_err(|_| {
            refused(
                "UnitOfWork.ConnectionInUse",
                "The request asked for its connection while it was still holding it.",
            )
        })
    }

    /// Leaves `work` until the request being served has done everything else, to be done then for
    /// each of `left` and before the transaction is committed. Left again, it is still done once,
    /// for everything it was left for. It is not done where the request fails.
    ///
    /// # Errors
    ///
    /// As `connection` refuses, but for writes kept back, which are sent before the end.
    pub fn leave_to_the_end(
        &self,
        work: &Arc<dyn AtTheEnd>,
        left: impl IntoIterator<Item = String>,
    ) -> Result<(), Failure> {
        let mut held = self.held()?;
        let already = held
            .at_the_end
            .iter()
            .position(|(already, _)| Arc::ptr_eq(already, work));
        if let Some(at) = already {
            held.at_the_end[at].1.extend(left);
        } else {
            held.at_the_end
                .push((Arc::clone(work), left.into_iter().collect()));
        }
        Ok(())
    }

    // Does what the request being served left to its end, one after another, and what that work
    // itself leaves after it.
    async fn what_was_left(&self) -> Result<(), Failure> {
        loop {
            // A connection left held is refused by what serves the request, once its scope is over.
            let Ok(mut held) = self.held() else {
                return Ok(());
            };
            if held.at_the_end.is_empty() {
                return Ok(());
            }
            let (work, left) = held.at_the_end.remove(0);
            drop(held);
            work.carry_out(left).await?;
        }
    }

    /// Runs `work` with its writes kept back and sent together, as one message where there are
    /// many. Anything that is not a write sends what was kept back first, and so does the end of
    /// the work: what the work wrote is in the transaction before it is
    /// committed, and a write that failed fails the work. Work that is already batching goes on as
    /// it was, and what it keeps back is sent when the batching it joined ends.
    ///
    /// # Errors
    ///
    /// `UnitOfWork.NothingUnderway` where no request is being served; whatever `work` fails with,
    /// with what was kept back never sent; or whatever sending fails with.
    pub async fn batching_writes<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: Future<Output = Result<T, Failure>>,
    {
        {
            let mut held = self.held()?;
            if held.batching.is_some() {
                drop(held);
                return work().await;
            }
            held.batching = Some(BatchingConnection::default());
        }
        let outcome = work().await;
        let mut held = self.held()?;
        let sent = match &outcome {
            Ok(_) => held.send().await,
            Err(_) => Ok(()),
        };
        let Served {
            transaction,
            batching,
            ..
        } = &mut *held;
        // Not letting go of what was prepared is not the work failing: everything it wrote has
        // been sent, and failing it would roll all of it back over what is left on a connection.
        // Where the work did fail, the failure may have failed the transaction, which then lets go
        // of nothing; what was prepared is left under names never used again, until the connection
        // is closed.
        if let Some(mut batching) = batching.take() {
            let _ = batching.let_go(transaction).await;
        }
        sent.and(outcome)
    }

    /// Writes with `sql` and `values`, and is handed nothing back. Where the work is batching and
    /// the statement is an insert, an update or a delete, it is kept back, as its statement prepared
    /// once and carried out with `values`; otherwise what was kept back is sent, and then it is,
    /// with its values written in.
    ///
    /// # Errors
    ///
    /// As `connection` refuses; `BatchingConnection.ValueNotGiven` where `sql` names a value it was
    /// not given; and the database's failure, of this write or of one kept back before it.
    pub async fn write(&self, sql: &str, values: &[Value]) -> Result<(), Failure> {
        let statement = with_values_written(sql, values)?;
        let mut held = self.held()?;
        let Served {
            transaction,
            batching,
            ..
        } = &mut *held;
        match batching {
            Some(batching) if is_kept_back(sql) => {
                batching.keep(transaction, sql, values, statement).await
            }
            _ => {
                if let Some(batching) = batching {
                    batching.flush(transaction).await?;
                }
                sqlx::raw_sql(AssertSqlSafe(statement))
                    .execute(&mut **transaction)
                    .await?;
                Ok(())
            }
        }
    }

    /// Writes with `sql` and `values`, which is to change exactly one row, and fails with `failure`
    /// when it does not. Where writes are being kept back that is found out when they are sent, and
    /// where they are not it is found out at once.
    ///
    /// # Errors
    ///
    /// As `write` fails, and with `failure` where the write did not change one row.
    pub async fn write_to_one_row(
        &self,
        sql: &str,
        values: &[Value],
        failure: FailureOf,
    ) -> Result<(), Failure> {
        let statement = with_values_written(sql, values)?;
        let mut held = self.held()?;
        let Served {
            transaction,
            batching,
            ..
        } = &mut *held;
        if let Some(batching) = batching {
            return batching
                .expecting_one_row(transaction, sql, values, statement, failure)
                .await;
        }
        let answer = sqlx::raw_sql(AssertSqlSafe(statement))
            .execute(&mut **transaction)
            .await?;
        if answer.rows_affected() == 1 {
            Ok(())
        } else {
            Err(failure())
        }
    }

    /// Runs `serve` inside a transaction it may write in, committed when it answers and rolled back
    /// when it fails.
    ///
    /// # Errors
    ///
    /// `UnitOfWork.AlreadyUnderway` when this task is already serving a request here: one command is
    /// one unit of work, and a second inside the first belongs to neither. Otherwise whatever `serve`
    /// fails with, and the transaction is rolled back; `UnitOfWork.ConnectionInUse` where `serve`
    /// answered but left its connection held, so that the transaction cannot be committed; or the
    /// database's failure to begin or end it.
    pub async fn in_transaction<T, Serve, Serving>(&self, serve: Serve) -> Result<T, Failure>
    where
        Serve: FnOnce() -> Serving,
        Serving: Future<Output = Result<T, Failure>>,
    {
        // Joining the transaction underway would have an outer rollback undo work the inner
        // command's sender was told was recorded; one of its own would let the outer one fail and
        // leave the inner one's work standing alone. Neither is worth having, so it is refused
        // here, where it is attempted.
        if self.serving().is_some() {
            return Err(refused(
                "UnitOfWork.AlreadyUnderway",
                "A command was sent while another request was being served, and one request is one unit of work.",
            ));
        }

        self.around(None, serve).await
    }

    /// Refuses where this task is already serving a request here: what a command that runs its own
    /// transactions is asked before it is let go on with nothing underway, since a command may not be
    /// sent from inside another request, whether or not it would open a transaction of its own.
    ///
    /// # Errors
    ///
    /// `UnitOfWork.AlreadyUnderway` where a request is being served here.
    pub fn refuse_if_underway(&self) -> Result<(), Failure> {
        if self.serving().is_some() {
            return Err(refused(
                "UnitOfWork.AlreadyUnderway",
                "A command was sent while another request was being served, and one request is one unit of work.",
            ));
        }
        Ok(())
    }

    /// Runs `serve` inside a read-only transaction, so that what it reads more than once it reads as
    /// of one moment, and it cannot write. A request already being served here is joined rather than
    /// refused: a query asked inside a command reads what the command has written, on its
    /// connection, and commits nothing of its own.
    ///
    /// # Errors
    ///
    /// Whatever `serve` fails with, and the transaction is rolled back; `UnitOfWork.ConnectionInUse`
    /// where `serve` answered but left its connection held; or the database's failure to begin or
    /// end it.
    pub async fn in_read_only_transaction<T, Serve, Serving>(
        &self,
        serve: Serve,
    ) -> Result<T, Failure>
    where
        Serve: FnOnce() -> Serving,
        Serving: Future<Output = Result<T, Failure>>,
    {
        if self.serving().is_some() {
            return serve().await;
        }
        self.around(
            Some("begin transaction isolation level repeatable read read only"),
            serve,
        )
        .await
    }

    // Serves inside a transaction begun by `begin`, or as the pool begins one where there is none,
    // committed when `serve` answers and rolled back when it fails.
    async fn around<T, Serve, Serving>(
        &self,
        begin: Option<&'static str>,
        serve: Serve,
    ) -> Result<T, Failure>
    where
        Serve: FnOnce() -> Serving,
        Serving: Future<Output = Result<T, Failure>>,
    {
        let transaction = self.begun(begin).await?;
        let slot: Slot = Arc::new(Mutex::new(Served {
            transaction,
            batching: None,
            at_the_end: Vec::new(),
        }));
        // Called inside the scope, so that anything `serve` does before it first waits is done as
        // part of the request too.
        let outcome = SERVING
            .scope((self.id, Arc::clone(&slot)), async move {
                let answer = serve().await?;
                self.what_was_left().await?;
                Ok(answer)
            })
            .await;

        // A connection held past the end of the request would keep the transaction from ever being
        // committed or rolled back, and waiting for it would wait for ever. The transaction rolls
        // back when what holds it lets go. A held connection is the only other owner of the slot
        // once the request's scope is over, since nothing else keeps one, so the slot is taken back
        // whole, transaction and all, exactly when nothing holds it.
        let Ok(served) = Arc::try_unwrap(slot) else {
            // Where the request failed, that failure is what went wrong, and the caller is owed it:
            // nothing was going to be committed, and the connection still being held is a second
            // mistake that would hide the first. Only a request that answered is refused, since its
            // answer would say the change was recorded when nothing can be. The failure is given as
            // it is, and not said as the database being out of reach: that is said only where the
            // connection cannot even roll back, and here it has not been asked to yet.
            return Err(outcome.err().unwrap_or_else(|| {
                refused(
                    "UnitOfWork.ConnectionInUse",
                    "The request's connection was still held when the request finished.",
                )
            }));
        };
        let Served { transaction, .. } = served.into_inner();
        match outcome {
            Ok(answer) => match transaction.commit().await {
                Ok(()) => Ok(answer),
                // A commit that could not reach the database is the database being out of reach.
                // Whether it was kept cannot be known: the database may have committed it and been
                // lost before it said so. Nothing is left to roll back either way.
                Err(failure) if is_unreachable(&failure) => Err(unreachable(Box::new(failure))),
                Err(failure) => Err(failure.into()),
            },
            Err(failure) => {
                // A failed rollback says nothing about what went wrong, and must not replace it.
                // But only a failure that says the database was lost, on a connection that cannot
                // even roll back, is the database being unreachable. One that merely looks like it,
                // an outside service timing out while the request holds its connection, leaves the
                // connection able to roll back, and is that failure and not the database's.
                let rolled_back = transaction.rollback().await.is_ok();
                if !rolled_back && is_unreachable(&*failure) {
                    return Err(unreachable(failure));
                }
                Err(failure)
            }
        }
    }
}

#[async_trait]
impl Transactions for UnitOfWork {
    /// Runs `work` inside a transaction it may write in, committed when it answers and rolled back
    /// when it fails.
    async fn in_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure> {
        UnitOfWork::in_transaction(self, || work).await
    }

    /// Runs `work` inside a read-only transaction, so that what it reads more than once it reads as
    /// of one moment.
    async fn in_read_only_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure> {
        UnitOfWork::in_read_only_transaction(self, || work).await
    }
}
