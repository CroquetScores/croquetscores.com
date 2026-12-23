//! When an account may next ask for emergency access, or nothing where it may ask now: so that
//! whoever opens the page is told to wait before they have written a message the site would only
//! refuse.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::moments::{AN_HOUR, shifted_by};
use crate::operations::emergency::ask_for_emergency_access::HOURS_BETWEEN_ASKINGS;
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};

/// When `account` may ask again, as it stands at `at`.
///
/// It is given the moment it is asked at, since a query carries none and nothing below the web
/// layer reads a clock.
#[derive(Debug)]
pub struct WhenEmergencyAccessMayBeAskedAgain {
    /// The account that may ask.
    pub account: AccountId,
    /// The moment it is asked at.
    pub at: ReadOnlyDate,
}

impl Query for WhenEmergencyAccessMayBeAskedAgain {
    type Answer = Option<ReadOnlyDate>;
}

/// What finding out when an account may ask again is done by.
pub struct WhenEmergencyAccessMayBeAskedAgainHandler {
    written: Arc<dyn EmailsWritten>,
}

impl std::fmt::Debug for WhenEmergencyAccessMayBeAskedAgainHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhenEmergencyAccessMayBeAskedAgainHandler")
            .finish_non_exhaustive()
    }
}

impl WhenEmergencyAccessMayBeAskedAgainHandler {
    /// Looking in `written` for when each account last asked.
    #[must_use]
    pub fn new(written: Arc<dyn EmailsWritten>) -> Self {
        Self { written }
    }
}

/// The moment an account's last asking is `HOURS_BETWEEN_ASKINGS` behind it, where that is still to
/// come. Counted
/// the way the asking is limited, from what the site wrote, so that the page and the refusal cannot
/// disagree about when.
#[async_trait]
impl QueryHandler for WhenEmergencyAccessMayBeAskedAgainHandler {
    type Query = WhenEmergencyAccessMayBeAskedAgain;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where a moment it moves is moved further from the start of 1970 than a moment can be, as
    /// `shifted_by` says, which no length the application moves by comes near.
    async fn handle(
        &self,
        query: &WhenEmergencyAccessMayBeAskedAgain,
    ) -> Result<Option<ReadOnlyDate>, Failure> {
        let whom = WrittenTo::EmergencyAccessBy(query.account.clone());
        let Some(last) = self.written.latest_at(&whom).await? else {
            return Ok(None);
        };
        let until = shifted_by(last, HOURS_BETWEEN_ASKINGS * AN_HOUR);
        Ok((until > query.at).then_some(until))
    }
}
