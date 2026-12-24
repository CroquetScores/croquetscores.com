//! Telling the site's administrator that a service the site needs cannot be reached: reCAPTCHA,
//! which registering and asking for a way back in ask whether whoever is asking is a person, or Have
//! I Been Pwned, which confirming and setting a password ask whether a password has been breached.
//! When one cannot be reached, what asked it goes no further, except that a way back in is still
//! sent. The administrator is told, so that the site is not quietly turning people away, or letting
//! them by unjudged.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::moments::{AN_HOUR, shifted_by};
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};

const REGISTRATIONS_SUSPENDED: &str = "Email.RegistrationsSuspended";

/// Telling the administrator that `service` cannot be reached.
#[derive(Debug)]
pub struct ReportUnreachableService {
    stamp: Stamp,
    /// The service, as the administrator knows it: one of the names the code that found it down
    /// gives, never anything a reader typed.
    pub service: String,
    /// The host of the website whose reader was turned away.
    pub website: String,
}

impl ReportUnreachableService {
    /// A report, made at `requested_at`.
    #[must_use]
    pub fn new(
        service: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            service: service.into(),
            website: website.into(),
        }
    }
}

impl Command for ReportUnreachableService {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What reporting a service unreachable is done by.
pub struct ReportUnreachableServiceHandler {
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    administrator: String,
}

impl std::fmt::Debug for ReportUnreachableServiceHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReportUnreachableServiceHandler")
            .finish_non_exhaustive()
    }
}

impl ReportUnreachableServiceHandler {
    /// Telling `administrator` through `queue`, counting what is written in `written`.
    #[must_use]
    pub fn new(
        queue: Arc<dyn EmailQueue>,
        written: Arc<dyn EmailsWritten>,
        administrator: impl Into<String>,
    ) -> Self {
        Self {
            queue,
            written,
            administrator: administrator.into(),
        }
    }
}

/// Telling the administrator, at most once an hour for each service, so that an outage does not
/// bury them in email. What is counted is what the site has written to the administrator about that
/// service, the same way every other email is counted.
///
/// It is asked for in a transaction of its own, by whatever found the service down, because the
/// work that found it was refused and recorded nothing: the telling must be kept although the rest
/// was not.
#[async_trait]
impl CommandHandler for ReportUnreachableServiceHandler {
    type Command = ReportUnreachableService;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` does, as it says an implementation may. Where a moment it moves is
    /// moved further from the start of 1970 than a moment can be, as `shifted_by` says, which no
    /// length the application moves by comes near.
    async fn handle(&self, command: &ReportUnreachableService) -> Result<(), Failure> {
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "A service was reported unreachable from no website of the site's.",
            )
        })?;
        let at = command.stamp().requested_at();
        let whom = WrittenTo::AdministratorAbout(command.service.clone());
        if self
            .written
            .count_since(&whom, shifted_by(at, -AN_HOUR))
            .await?
            > 0
        {
            return Ok(());
        }
        self.queue
            .queue(EmailToQueue {
                kind: REGISTRATIONS_SUSPENDED.to_owned(),
                to: self.administrator.clone(),
                account: None,
                reply_to: None,
                // The site's own language: the administrator reads what the site is written in,
                // not whatever the reader who was turned away asked for.
                language: "en".to_owned(),
                website: website.host().to_owned(),
                fill: BTreeMap::from([
                    ("service".to_owned(), command.service.clone()),
                    ("when".to_owned(), at.to_iso_string()),
                ]),
                link_works_until: None,
                queued_at: at,
            })
            .await?;
        self.written
            .record(&whom, REGISTRATIONS_SUSPENDED, at)
            .await
    }
}
