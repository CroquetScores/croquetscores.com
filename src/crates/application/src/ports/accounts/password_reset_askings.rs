//! A record of how often each IP address has asked for a way back in, kept so that the forgot
//! password page cannot be used to try address after address.
//!
//! It counts the asking, not what was sent: how often an address is written to is counted with
//! every other email (`EmailsWritten`). An asking is written down as it is made, under a lock held
//! by the address it came from, so that askings sent all at once are counted one after another
//! rather than all of them finding room.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// Where the askings for a way back in are counted.
#[async_trait]
pub trait PasswordResetAskings: Send + Sync + 'static {
    /// Counts this asking from `ip_address` at `at` and writes it down, or says it is held, at
    /// `most` an hour, and writes nothing, since an asking nobody is going to act on is not one to
    /// count. True is let through. The most is given with every asking, rather than kept here, so
    /// that the page that asks is the one place it is decided.
    ///
    /// # Errors
    ///
    /// The record's own failure.
    async fn ask(&self, ip_address: &str, at: ReadOnlyDate, most: u32) -> Result<bool, Failure>;
}
