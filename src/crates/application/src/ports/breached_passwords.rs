//! What the application wants of the place a password is asked about.
//!
//! Which passwords have appeared in a breach is not something the site can know for itself, so it
//! is asked of an outside service, and the answer is yes, no, or that the service could not be
//! reached: never a guess. Which passwords are allowed otherwise is the password's own rule; this
//! asks about whatever it is given, as the reader meant it rather than as their keyboard spelled it.

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// Where a password is asked about.
#[async_trait]
pub trait BreachedPasswords: Send + Sync + 'static {
    /// Whether `password` is among those known to have been breached.
    ///
    /// # Errors
    ///
    /// `BreachedPasswords.Unreachable` when the service could not be reached, so that a password
    /// nobody checked is neither allowed nor refused here: what that means, refusing it or
    /// suspending registering, is the caller's to say.
    async fn is_breached(&self, password: &str) -> Result<bool, Failure>;
}
