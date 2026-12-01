//! Runs every command inside a transaction it writes in: committed when the command answers, and
//! rolled back when it fails, so that what a command did is kept whole or not at all. It stands in
//! the commands' line of the mediator, around the handler and whatever comes after it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::behaviour::{Behaviour, Next, Outcome, Request};

use crate::unit_of_work::UnitOfWork;

/// The behaviour that gives each command its unit of work's transaction.
#[derive(Debug)]
pub struct TransactionBehaviour {
    unit_of_work: Arc<UnitOfWork>,
}

impl TransactionBehaviour {
    /// Commands run in transactions of `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl Behaviour for TransactionBehaviour {
    async fn invoke<'a>(&self, _request: &'a Request, next: Next<'a>) -> Outcome {
        self.unit_of_work.in_transaction(next).await
    }
}
