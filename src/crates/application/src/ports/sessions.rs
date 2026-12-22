//! What the site wants of the place sessions are kept (sessions.feature).
//!
//! A session is an id a browser holds and an account it belongs to. Whoever keeps them keeps no
//! id: an id is what a browser sends back, and a table of them would be a table of ways in. What
//! is kept is enough to recognise an id that is sent back, and useless to anybody who takes it.
//!
//! Nothing here is a command of the application's, because a session is not something an account
//! records: it is how a browser is recognised between one page and the next, and is the web tier's
//! to hold. The trait lives here because the web tier may not name what a database looks like.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// Where sessions are kept.
#[async_trait]
pub trait Sessions: Send + Sync + 'static {
    /// A new session for `account`, started at `at`, answered with the id its browser is to hold.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn start(&self, account: &AccountId, at: ReadOnlyDate) -> Result<String, Failure>;

    /// The account `id` signs in to as of `at`, or nothing when it names no session, or one that
    /// has not been used for 90 days. Using a session starts its 90 days again, and that use is
    /// written down at most once an hour, so that reading a page does not become a write.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn reader_of(&self, id: &str, at: ReadOnlyDate) -> Result<Option<AccountId>, Failure>;

    /// Ends the session `id` names, if any. Ending one ends no other, and an id that names none is
    /// not refused.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn end(&self, id: &str) -> Result<(), Failure>;

    /// Ends every session `account` has, on every browser it is signed in on.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn end_every_one_for(&self, account: &AccountId) -> Result<(), Failure>;
}
