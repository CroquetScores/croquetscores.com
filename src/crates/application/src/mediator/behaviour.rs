//! What every request of one kind passes through on its way to its handler: logging, validation, a
//! transaction.
//!
//! A behaviour is given the request as the mediator holds it, and the rest of the way as `next`.
//! One that does not call `next` has answered the request itself; one that does waits for what
//! comes back, or the failure, and sees it on the way out. The mediator holds behaviours of every
//! kind of request alike, so the request and its answer are type-erased here and the mediator
//! restores their types. Everything can be sent between threads, since a request is waited on and
//! may be moved while it waits.

use std::any::Any;
use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// A request, erased: a command or a query of any kind.
pub type Request = dyn Any + Send + Sync;

/// What a request is answered with, erased: the answer, boxed as its type, or the failure.
pub type Outcome = Result<Box<dyn Any + Send>, Failure>;

/// The answering of a request, still to be waited on.
pub type Answering<'a> = Pin<Box<dyn Future<Output = Outcome> + Send + 'a>>;

/// The rest of the way: the behaviours after this one, then the handler. Called at most once: a
/// request is carried out once, and one tried again after a refusal for concurrency is tried again
/// by whoever sent it, in a transaction of its own, since the one it was refused in is spent.
pub type Next<'a> = Box<dyn FnOnce() -> Answering<'a> + Send + 'a>;

/// What the mediator says about a request, beside the request itself, which a behaviour cannot ask
/// of a request it holds type-erased.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct About {
    /// Whether the request runs its own transactions, and is to be given none.
    pub runs_its_own_transactions: bool,
}

/// Something every request of one side of the mediator passes through.
#[async_trait]
pub trait Behaviour: Send + Sync + 'static {
    /// Handles `request`, of which the mediator says `about`, calling `next` for the rest of the way
    /// where it means to go on.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn invoke<'a>(&self, request: &'a Request, about: About, next: Next<'a>) -> Outcome;
}
