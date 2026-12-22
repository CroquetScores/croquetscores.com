//! Where an email waits to be sent: put there in the transaction of the command that wrote it, so
//! that an email is never sent for something that was not kept, nor something kept without its
//! email. What sends it, and when, is the queue's own.

use std::collections::BTreeMap;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// An email to be sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailToQueue {
    /// The kind of email, which says what it is written from, such as `Email.ConfirmAddress`.
    pub kind: String,
    /// The address it goes to, as the account was registered with it.
    pub to: String,
    /// The account it is written to, where there is one; an email to an account that is forgotten
    /// before it is sent is not sent.
    pub account: Option<AccountId>,
    /// Where a reply goes, where it is not the site.
    pub reply_to: Option<String>,
    /// The language to write it in, as a tag such as `en`.
    pub language: String,
    /// The host of the website it is written from.
    pub website: String,
    /// What fills the email's gaps, by name: a link, say.
    pub fill: BTreeMap<String, String>,
    /// When the link it carries stops working, where it carries one: an email that could only be
    /// sent after that is not sent.
    pub link_works_until: Option<ReadOnlyDate>,
    /// When it was queued, which is when the command that wrote it was asked for.
    pub queued_at: ReadOnlyDate,
}

/// Where emails wait to be sent.
#[async_trait]
pub trait EmailQueue: Send + Sync + 'static {
    /// Puts `email` in the queue, in the transaction of the request being served.
    ///
    /// # Errors
    ///
    /// The queue's own failure.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn queue(&self, email: EmailToQueue) -> Result<(), Failure>;
}
