//! Runs every query inside a read-only transaction, so that what it reads more than once it reads as
//! of one moment, and it cannot write. It stands in the queries' line of the mediator. A query asked
//! inside a command joins the command's transaction.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::behaviour::{About, Behaviour, Next, Outcome, Request};

use crate::unit_of_work::UnitOfWork;

/// The behaviour that gives each query its unit of work's read-only transaction.
#[derive(Debug)]
pub struct ReadOnlyTransactionBehaviour {
    unit_of_work: Arc<UnitOfWork>,
}

impl ReadOnlyTransactionBehaviour {
    /// Queries run in read-only transactions of `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl Behaviour for ReadOnlyTransactionBehaviour {
    /// Handles `request`, of which the mediator says `about`, calling `next` for the rest of the
    /// way where it means to go on.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn invoke<'a>(&self, _request: &'a Request, _about: About, next: Next<'a>) -> Outcome {
        self.unit_of_work.in_read_only_transaction(next).await
    }
}
