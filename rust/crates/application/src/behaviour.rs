//! What every request of one kind passes through on its way to its handler: logging, validation, a
//! transaction.
//!
//! A behaviour is given the request as the mediator holds it, and the rest of the way as `next`.
//! One that does not call `next` has answered the request itself; one that does sees what comes
//! back, or the failure, on the way out. The mediator holds behaviours of every kind of request
//! alike, so the request and its answer are type-erased here and the mediator restores their types.

use std::any::Any;

use crate::failure::Failure;

/// What a request is answered with, erased: the answer, boxed as its type, or the failure.
pub type Outcome = Result<Box<dyn Any>, Failure>;

/// Something every request of one side of the mediator passes through.
pub trait Behaviour: Send + Sync + 'static {
    /// Handles `request`, calling `next` for the rest of the way where it means to go on.
    fn invoke(&self, request: &dyn Any, next: &mut dyn FnMut() -> Outcome) -> Outcome;
}
