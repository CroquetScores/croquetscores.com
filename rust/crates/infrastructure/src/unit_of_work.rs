//! The connection the request being served is running on, and the transaction around it. The event
//! store, a repository or a projection asks for the connection rather than being handed one, so
//! that everything one request touches is on the same connection and inside the same transaction.
//!
//! It lives here rather than in the application because nothing in the application or the domain has
//! any use for it: what asks is always an adapter, and what it gets back is a Postgres connection.
//!
//! The transaction belongs to the request and not to the unit of work, which is shared by every
//! request the site serves at once. It is held in a task-local slot, set for as long as the request
//! is being served and nowhere else, as the old site holds it in async local storage: a field would
//! be one transaction for every request in flight, and each would end up writing inside another's.
//! Since the request owns it, a request that is dropped part way, timed out or cancelled or
//! panicking, drops its transaction with it, which rolls it back and gives the connection back.
//!
//! A piece of work may ask for its writes to be kept back and sent together, which is what makes
//! a rebuild of every read model something that finishes (batching_connection.feature). What is
//! kept back belongs to the request too, and is held beside its transaction.
//!
//! A command is given a transaction it writes in, by the transaction behaviour, and a query a
//! read-only one, by the read-only transaction behaviour, which joins a command already underway.
//! A command that runs its own transactions is given neither, and begins them through the
//! application's transactions, which this is too.

use std::future::Future;
use std::ops::DerefMut;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::transactions::{Transactions, Work};
use croquetscores_domain::refused::Refused;
use sqlx::{AssertSqlSafe, PgConnection, PgPool, Postgres, Transaction};
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::batching_connection::{
    BatchingConnection, FailureOf, Value, is_kept_back, with_values_written,
};

type Underway = Transaction<'static, Postgres>;

// What a request being served holds: its transaction, and the writes it has kept back, while it is
// batching.
struct Served {
    transaction: Option<Underway>,
    batching: Option<BatchingConnection>,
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
}

/// The connection of the request being served, held until it is let go.
pub struct Connection(OwnedMutexGuard<Served>);

impl Connection {
    /// The connection itself, to run a query on.
    pub fn get(&mut self) -> &mut PgConnection {
        self.0.connection()
    }
}

impl Served {
    fn connection(&mut self) -> &mut PgConnection {
        self.transaction
            .as_mut()
            .expect("a connection is only given out while a request is underway")
            .deref_mut()
    }

    // Sends what was kept back, where anything was.
    async fn send(&mut self) -> Result<(), Failure> {
        let Self {
            transaction: Some(transaction),
            batching: Some(batching),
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

impl UnitOfWork {
    /// A unit of work that takes its connections from `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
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
        held.batching = None;
        sent.and(outcome)
    }

    /// Writes with `sql` and `values`, and is handed nothing back. Where the work is batching and
    /// the statement is an insert, an update or a delete, it is kept back; otherwise what was kept
    /// back is sent, and then it is.
    ///
    /// # Errors
    ///
    /// As `connection` refuses; `BatchingConnection.ValueNotGiven` where `sql` names a value it was
    /// not given; and the database's failure, of this write or of one kept back before it.
    pub async fn write(&self, sql: &str, values: &[Value]) -> Result<(), Failure> {
        let statement = with_values_written(sql, values)?;
        let mut held = self.held()?;
        let Served {
            transaction: Some(transaction),
            batching,
        } = &mut *held
        else {
            unreachable!("a request being served holds its transaction until it is over")
        };
        match batching {
            Some(batching) if is_kept_back(sql) => batching.keep(transaction, &statement).await,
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
            transaction: Some(transaction),
            batching,
        } = &mut *held
        else {
            unreachable!("a request being served holds its transaction until it is over")
        };
        if let Some(batching) = batching {
            return batching
                .expecting_one_row(transaction, &statement, failure)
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
    /// fails with, after the transaction is rolled back.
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
    /// Whatever `serve` fails with, after the transaction is rolled back; or the database's failure
    /// to begin or end it.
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
        let begun = match begin {
            Some(statement) => self.pool.begin_with(statement).await?,
            None => self.pool.begin().await?,
        };
        let slot: Slot = Arc::new(Mutex::new(Served {
            transaction: Some(begun),
            batching: None,
        }));
        // Called inside the scope, so that anything `serve` does before it first waits is done as
        // part of the request too.
        let outcome = SERVING
            .scope((self.id, Arc::clone(&slot)), async move { serve().await })
            .await;

        // A connection held past the end of the request would keep the transaction from ever being
        // committed or rolled back, and waiting for it would wait for ever. It is refused instead,
        // and the transaction rolls back when what holds it lets go.
        let Ok(mut held) = slot.try_lock() else {
            return Err(refused(
                "UnitOfWork.ConnectionInUse",
                "The request's connection was still held when the request finished.",
            ));
        };
        let transaction = held
            .transaction
            .take()
            .expect("the transaction of the request being served");
        drop(held);
        match outcome {
            Ok(answer) => {
                transaction.commit().await?;
                Ok(answer)
            }
            Err(failure) => {
                // A failed rollback says nothing about what went wrong, and must not replace it.
                let _ = transaction.rollback().await;
                Err(failure)
            }
        }
    }
}

#[async_trait]
impl Transactions for UnitOfWork {
    async fn in_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure> {
        UnitOfWork::in_transaction(self, || work).await
    }

    async fn in_read_only_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure> {
        UnitOfWork::in_read_only_transaction(self, || work).await
    }
}
