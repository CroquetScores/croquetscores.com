//! What sends an email, once it is written.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// An email written and ready to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingEmail {
    /// The address it goes to.
    pub to: String,
    /// The address it comes from.
    pub from: String,
    /// Where a reply goes, where it is not `from`.
    pub reply_to: Option<String>,
    /// Its subject.
    pub subject: String,
    /// Its body.
    pub body: String,
}

/// What sends emails.
#[async_trait]
pub trait EmailSender: Send + Sync + 'static {
    /// Sends `email`, at `at`.
    ///
    /// # Errors
    ///
    /// The sender's own failure, which the queue tries again after.
    async fn send(&self, email: OutgoingEmail, at: ReadOnlyDate) -> Result<(), Failure>;
}
