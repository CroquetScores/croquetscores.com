//! What has been written to whom, kept after the email itself is sent, so that how much an inbox is
//! sent can be limited by what was sent rather than by what is still waiting.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// Whom an email was written to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrittenTo {
    /// An account.
    Account(AccountId),
    /// An address with no account, by the keyed hash of it.
    EmailAddressHash(String),
    /// The administrators, about something.
    AdministratorAbout(String),
    /// Whoever asked for emergency access, by the account they asked as.
    EmergencyAccessBy(AccountId),
}

/// The record of emails written.
#[async_trait]
pub trait EmailsWritten: Send + Sync + 'static {
    /// Records that an email of `kind` was written to `whom` at `at`.
    ///
    /// # Errors
    ///
    /// The record's own failure.
    async fn record(&self, whom: &WrittenTo, kind: &str, at: ReadOnlyDate) -> Result<(), Failure>;

    /// How many emails were written to `whom` after `since`. Two requests counting for one whoever
    /// at once count one after the other, so that both cannot find room for one more.
    ///
    /// # Errors
    ///
    /// The record's own failure.
    async fn count_since(&self, whom: &WrittenTo, since: ReadOnlyDate) -> Result<u64, Failure>;

    /// How many emails of `kind` were written to `whom` after `since`, or in all where there is no
    /// `since`. Two requests counting for one whoever at once count one after the other, as they do
    /// for `count_since`.
    ///
    /// # Errors
    ///
    /// The record's own failure.
    async fn count_of_kind(
        &self,
        whom: &WrittenTo,
        kind: &str,
        since: Option<ReadOnlyDate>,
    ) -> Result<u64, Failure>;

    /// When the latest email to `whom` was written, where one was.
    ///
    /// # Errors
    ///
    /// The record's own failure.
    async fn latest_at(&self, whom: &WrittenTo) -> Result<Option<ReadOnlyDate>, Failure>;
}
