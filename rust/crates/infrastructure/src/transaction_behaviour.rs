//! Runs every command inside a transaction it writes in: committed when the command answers, and
//! rolled back when it fails, so that what a command did is kept whole or not at all. It stands in
//! the commands' line of the mediator, around the handler and whatever comes after it.
//!
//! A command that says it runs its own transactions is given none, and goes on with nothing
//! underway, to open its own as it needs them; it is still refused where a request is already
//! being served, since a command may not be sent from inside another.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::behaviour::{About, Behaviour, Next, Outcome, Request};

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
    /// Handles `request`, of which the mediator says `about`, calling `next` for the rest of the
    /// way where it means to go on.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn invoke<'a>(&self, _request: &'a Request, about: About, next: Next<'a>) -> Outcome {
        if about.runs_its_own_transactions {
            self.unit_of_work.refuse_if_underway()?;
            return next().await;
        }
        self.unit_of_work.in_transaction(next).await
    }
}
