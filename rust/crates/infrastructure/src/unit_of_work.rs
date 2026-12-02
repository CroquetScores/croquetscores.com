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
//! Only commands are given a transaction so far, by the transaction behaviour. The read-only one a
//! query runs in (the old site's `ReadOnlyTransactionBehaviour.feature`) is not ported yet, and until
//! it is, a query that asks for the connection is refused with `UnitOfWork.NothingUnderway`. No
//! query that reads the database is ported yet either.

use std::future::Future;
use std::ops::DerefMut;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use tokio::sync::{Mutex, OwnedMutexGuard};

type Underway = Transaction<'static, Postgres>;
type Slot = Arc<Mutex<Option<Underway>>>;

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
pub struct Connection(OwnedMutexGuard<Option<Underway>>);

impl Connection {
    /// The connection itself, to run a query on.
    pub fn get(&mut self) -> &mut PgConnection {
        self.0
            .as_mut()
            .expect("a connection is only given out while a request is underway")
            .deref_mut()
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
    pub fn connection(&self) -> Result<Connection, Failure> {
        // The slot holds the transaction for as long as the request is being served: it is taken
        // out only once the request's scope is over, when nothing can ask here any more.
        let slot = self.serving().ok_or_else(|| {
            refused(
                "UnitOfWork.NothingUnderway",
                "Nothing is being served, so there is no connection to give out.",
            )
        })?;
        let held = slot.try_lock_owned().map_err(|_| {
            refused(
                "UnitOfWork.ConnectionInUse",
                "The request asked for its connection while it was still holding it.",
            )
        })?;
        Ok(Connection(held))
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

        let slot: Slot = Arc::new(Mutex::new(Some(self.pool.begin().await?)));
        // Called inside the scope, so that anything `serve` does before it first waits is done as part
        // of the request too.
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
