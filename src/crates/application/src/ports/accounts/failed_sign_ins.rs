//! The attempts at signing in that failed, kept so that the sign in page cannot be used to guess
//! passwords.
//!
//! An attempt is written down as it is made rather than once it has failed, and forgotten again if
//! it works. Written afterwards, every attempt made at the same moment would count before any of
//! them had been written, each would find the address under its limit, and a limit of ten would
//! stop nobody willing to send eleven at once. Checking a password is slow on purpose, which is
//! exactly how long that gap would be.
//!
//! It counts by email address and by the address the attempt came from. Both are counted whether
//! or not the email address has an account, so that being held says nothing about which addresses
//! exist. The email address is counted as it is given: writing it the same way each time, trimmed
//! and in lower case, is for whoever asks, so that writing it another way does not count afresh.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// How many attempts an hour each limit allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MostAnHour {
    /// The attempts an hour allowed at signing in as one email address.
    pub by_email_address: u32,
    /// The attempts an hour allowed from one IP address.
    pub by_ip_address: u32,
}

/// What came of counting one attempt at signing in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInAttempt {
    /// One of the limits was already reached, so nothing is to be tried and nothing was written.
    Held,
    /// The attempt was counted and written down as this, which is what to forget if it works.
    Written(String),
}

/// Where the attempts at signing in are counted.
#[async_trait]
pub trait FailedSignIns: Send + Sync + 'static {
    /// Counts an attempt at signing in as `email_address` from `ip_address`, made at `at`, against
    /// both limits over the hour before it, and writes it down; or says it is held, and writes
    /// nothing, because an attempt nobody is going to make is not one to count.
    ///
    /// Attempts made at once are counted one after another rather than all of them finding room.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn attempt(
        &self,
        email_address: &str,
        ip_address: &str,
        at: ReadOnlyDate,
        most_an_hour: MostAnHour,
    ) -> Result<SignInAttempt, Failure>;

    /// That the attempt written down as `written` worked, so it counts for nothing.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn it_worked(&self, written: &str) -> Result<(), Failure>;
}
