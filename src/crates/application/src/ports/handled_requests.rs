//! The requests already carried out, by the id whoever asked gave them.
//!
//! A request sent twice, because its answer was lost on its way back, carries the same id both
//! times, and is to happen once. The id is kept in the same transaction as whatever the request
//! did, so that it is remembered if and only if the work was kept: remembered first, a failure
//! afterwards would leave the retry told it had already happened when nothing had.
//!
//! Only commands that mint something new need this. One that changes a thing already there is
//! caught by the event store, which refuses a second append expecting the version the first moved
//! past.
//!
//! What a request is remembered as is the handler's to say, and the bare id is not always enough.
//! The id is whatever the address a form was sent to says, so an id claimed by one kind of request
//! can be carried by another, and a handler that must not take that for a retry remembers the id
//! together with what it was asked about: confirming an address, for one, remembers the account its
//! link names as well.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// Where the requests already carried out are remembered.
#[async_trait]
pub trait HandledRequests: Send + Sync + 'static {
    /// Whether `request` is one nobody has carried out yet, marking it carried out when it is. False
    /// says the work is already done, and whoever asked is to be answered as the first asking was.
    /// `at` is when the request says it was asked for, so that the claim is stamped with the same
    /// moment as everything else the request records.
    ///
    /// # Errors
    ///
    /// `HandledRequests.AskedInTheFuture` when `at` is later than now: a request is stamped where it
    /// arrives, so one from later is a mistake, and its claim would forget claims it has no business
    /// forgetting. Otherwise the store's own failure.
    async fn claim(&self, request: &str, at: ReadOnlyDate) -> Result<bool, Failure>;

    /// Whether `request` has been carried out, without claiming it, as of `at`, when the asking
    /// request was asked for: a claim old enough that claiming would forget it has not been, so that
    /// asking and claiming agree. What asks is whatever has to show a reader where they stand before
    /// anything is done: asking must not be what spends the thing asked about.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn was_handled(&self, request: &str, at: ReadOnlyDate) -> Result<bool, Failure>;
}
