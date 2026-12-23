//! Telling the administrator that the site failed on a request (`error_report.feature`).
//!
//! The reader is shown a reference and the log has the cause, but nobody reads the log until they
//! are told something is in it. So the administrator is emailed, but not about every failure: a
//! site that is broken tends to fail on every request, and an email for each would fill the inbox,
//! risk the mail provider stopping the site's sending altogether, and say no more after the first
//! few than before.
//!
//! As with the database being unreachable (`database_outage.rs`), the email goes straight to
//! whatever sends email and the count is kept in the running site's memory. A failure can be the
//! database, which the email queue is in, and a queue that was failing could not say that it was.
//! A site that is restarted forgets, and where more than one copy is running each counts for
//! itself, so an hour may see a few more than the limit. That was accepted over a count that could
//! not be kept when it matters.
//!
//! What the email says is chosen with care. It gives the address asked for without its query,
//! because a query can carry a link that signs somebody in, and it does not give the failure's
//! message, because a message can carry what somebody typed. The reference is what finds the log's
//! entry, which has both. The error mapping hands over only the address's path (errors.rs), and
//! never the failure, so neither can be told by mistake.
//!
//! Whatever goes wrong with the telling is logged and not shown, and a try that failed counts as a
//! try, so that a mail server that is down is not asked again by every request that fails.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::ports::email::email_writer::{EmailToWrite, EmailWriter};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use tokio::runtime::Handle;
use tokio::sync::watch;

use crate::alerts::database_outage::{Log, Sending};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{ErrorReport, FailedRequest};
use crate::serving::site::Placed;

/// How many emails the administrator is sent about failures in an hour.
const MOST_IN_AN_HOUR: usize = 4;

const AN_HOUR_IN_MILLISECONDS: u64 = 60 * 60 * 1000;

/// What whatever goes wrong with the telling is logged as.
pub const COULD_NOT_TELL: &str = "Could not tell the administrator the site failed.";

/// What telling the administrator is done with.
///
/// Its `Debug` writes out its name alone, leaving out the addresses, which are people's, and the
/// ports it asks.
pub struct TellingOfFailures {
    /// Who is told.
    pub administrator: String,
    /// The address the email is sent from: the site's own.
    pub from: String,
    /// What writes the email.
    pub writer: Arc<dyn EmailWriter>,
    /// What sends it.
    pub sender: Arc<dyn EmailSender>,
}

impl fmt::Debug for TellingOfFailures {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TellingOfFailures")
            .finish_non_exhaustive()
    }
}

/// Tells the administrator of each request the site failed on, if the hour has room, and waits
/// for what it has told when asked to. Shared by every request, since what it counts is across
/// them all.
///
/// Its `Debug` writes out its name alone, since what it holds is when it told and what it tells
/// with.
pub struct EmailedErrorReport {
    telling: Arc<TellingOfFailures>,
    // The moments of the requests the administrator was told of, as milliseconds since 1970: those
    // within an hour of the last request counted, since none further off can count again.
    told: Mutex<Vec<i64>>,
    // How many emails are being written or sent, which a wait waits to see come to nothing, as
    // the database outage counts its own.
    sending: Arc<watch::Sender<usize>>,
}

impl fmt::Debug for EmailedErrorReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EmailedErrorReport")
            .finish_non_exhaustive()
    }
}

impl EmailedErrorReport {
    /// What tells the administrator with `telling`, having told them of nothing yet.
    #[must_use]
    pub fn new(telling: TellingOfFailures) -> Self {
        Self {
            telling: Arc::new(telling),
            told: Mutex::new(Vec::new()),
            sending: Arc::new(watch::Sender::new(0)),
        }
    }

    // Whether a request stamped `now` is to tell, and if it is, counting it as told, under the one
    // lock: so that requests failing at the same moment cannot between them send more than the
    // limit.
    fn room_in_the_hour(&self, now: i64) -> bool {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        // Within an hour either side, so that requests stamped out of order count against one
        // another, and a stamp far in the future does not use up the hour for as long as it is
        // ahead.
        told.retain(|moment| now.abs_diff(*moment) < AN_HOUR_IN_MILLISECONDS);
        if told.len() >= MOST_IN_AN_HOUR {
            return false;
        }
        told.push(now);
        true
    }

    /// Ends once everything told so far has been sent or has failed, including what is told while
    /// it waits.
    pub async fn settled(&self) {
        // The count's sender is held by this, so it cannot be dropped while this waits, which is
        // the one way the wait could end without the count coming to nothing.
        let _ = self.sending.subscribe().wait_for(|count| *count == 0).await;
    }
}

impl ErrorReport for EmailedErrorReport {
    // Does not wait: the email is written and sent on a task of its own, so that a mail provider
    // that is slow or hanging cannot hold up the answer the reader is owed.
    fn tell(&self, failed: &FailedRequest<'_>, reference: &str, log: Arc<dyn Log>) {
        // A request whose moment was never stamped, because the site was put together without the
        // stamping over the route that failed, is still owed its answer, so it is logged rather
        // than refused. It has no moment to count from, so it counts as nothing.
        let Some(requested_at) = failed.extensions.get::<RequestedAt>().copied() else {
            log.error(
                &Failure::from("The request was never stamped with the moment it arrived."),
                COULD_NOT_TELL,
            );
            return;
        };
        // Asked rather than assumed, as the database outage asks, since spawning without a runtime
        // panics, and a panic here would cost the reader their answer. No scenario makes it, since
        // every scenario runs on a runtime as the site does.
        let Ok(runtime) = Handle::try_current() else {
            log.error(
                &Failure::from("There is no runtime to send the email on."),
                COULD_NOT_TELL,
            );
            return;
        };
        let at = requested_at.moment();
        if !self.room_in_the_hour(at.to_millis()) {
            return;
        }
        // Read before the task is spawned, since the request is not the task's to keep. Read from
        // the extension itself rather than through `served_as_of`, which panics on a request
        // placed on no website: that is a failure to write, logged once it is counted.
        let served_as = failed
            .extensions
            .get::<Placed>()
            .map(|placed| placed.served_as);
        let asked = format!("{} {}", failed.method, failed.path);
        let reference = reference.to_owned();

        let telling = Arc::clone(&self.telling);
        let sending = Sending::begun(&self.sending);
        let sent =
            runtime.spawn(async move { send(&telling, served_as, at, asked, reference).await });
        // Watched from a task of its own, so that a writer or a sender that panics is logged as
        // any other failure is.
        runtime.spawn(async move {
            let failure = match sent.await {
                Ok(Ok(())) => None,
                Ok(Err(failure)) => Some(failure),
                Err(ended) => Some(Failure::from(ended)),
            };
            if let Some(failure) = failure {
                log.error(&failure, COULD_NOT_TELL);
            }
            drop(sending);
        });
    }
}

async fn send(
    telling: &TellingOfFailures,
    served_as: Option<Website>,
    at: ReadOnlyDate,
    asked: String,
    reference: String,
) -> Result<(), Failure> {
    let served_as = served_as.ok_or("The request was never placed on a website.")?;
    let written = telling.writer.write(&EmailToWrite {
        kind: "Email.UnhandledError".to_owned(),
        // The site's own language: the administrator reads what the site is written in, not
        // whatever the reader who met the failure asked for.
        language: "en".to_owned(),
        website: served_as.host().to_owned(),
        fill: BTreeMap::from([
            ("when".to_owned(), at.to_iso_string()),
            ("asked".to_owned(), asked),
            ("reference".to_owned(), reference),
        ]),
    })?;
    telling
        .sender
        .send(
            OutgoingEmail {
                to: telling.administrator.clone(),
                from: telling.from.clone(),
                reply_to: None,
                subject: written.subject,
                body: written.body,
            },
            at,
        )
        .await
}
