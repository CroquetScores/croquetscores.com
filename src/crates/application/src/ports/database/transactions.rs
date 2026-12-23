//! Running work inside a transaction, for the few commands that have to run their own.
//!
//! Almost nothing needs this. A command is given one transaction around the whole of it before its
//! handler is called, and a handler that simply does its work inside that one never has to know
//! this exists. What needs it is a handler that must let go of its connection partway through,
//! because it has to ask another site something, and a transaction held open across the network
//! holds a connection open with it.
//!
//! It says what is to happen and not what it happens on. No connection comes back from it and no
//! database is named in it, which is what keeps it something the application may hold: the unit of
//! work behind it is infrastructure, and what asks for a connection is always an adapter.

use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// Work to be run inside a transaction. A future rather than something that makes one, since a
/// future does nothing until it is waited on, and it is waited on inside the transaction. It answers
/// with nothing, so that the trait can be held as an object: what the work finds out, it writes
/// into something it borrowed.
pub type Work<'a> = Pin<Box<dyn Future<Output = Result<(), Failure>> + Send + 'a>>;

/// Where transactions are begun.
#[async_trait]
pub trait Transactions: Send + Sync + 'static {
    /// Runs `work` inside a transaction it may write in, committed when it answers and rolled back
    /// when it fails.
    ///
    /// # Errors
    ///
    /// `UnitOfWork.AlreadyUnderway` where a transaction is already underway: one command is one
    /// unit of work, and a second inside the first belongs to neither. Otherwise whatever `work`
    /// fails with.
    async fn in_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure>;

    /// Runs `work` inside a read-only transaction, so that what it reads more than once it reads as
    /// of one moment. Joins the transaction already underway where there is one.
    ///
    /// # Errors
    ///
    /// Whatever `work` fails with.
    async fn in_read_only_transaction<'a>(&self, work: Work<'a>) -> Result<(), Failure>;
}
