//! Telling the administrator that the database cannot be reached (`database_outage.feature`).
//!
//! Every email the site sends otherwise goes through the email queue, which is in the database,
//! so this one cannot: it is written and handed straight to whatever sends email. And how long
//! ago the administrator was last told is kept here, in the running site's memory, because that
//! is the one place that is still there when the database is not.
//!
//! Memory is a weaker place to count from. A site that is restarted forgets, and where more than
//! one copy is running each counts for itself, so an outage may send a few more than the limit
//! says. That was accepted, over a count that could not be kept when it matters
//! (`databaseUnavailable.feature`).
//!
//! Whatever goes wrong with the telling is logged and not shown: the reader is owed the answer to
//! what they asked, which is that it cannot be done just now. And a try that failed counts as a
//! try, since a mail server that is down as well would otherwise be asked again by every request
//! while the database is down, which is when the site can least afford it.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::Extensions;
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::email_writer::{EmailToWrite, EmailWriter};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use tokio::runtime::Handle;
use tokio::sync::watch;

use crate::requested_at::RequestedAt;
use crate::site::Placed;

const A_MINUTE_IN_MILLISECONDS: u64 = 60 * 1000;

/// What whatever goes wrong with the telling is logged as.
pub const COULD_NOT_TELL: &str = "Could not tell the administrator the database cannot be reached.";

/// Where a failure to tell the administrator is written.
///
/// Handed in with each request, as the TypeScript site uses the request's own logger, so that a
/// line says which request it was about. The web tier has no log of its own yet: the answer to a
/// failure (`errors.ts`, to come) will hand in one that writes to the server's logger, under the
/// request it is answering.
pub trait Log: Send + Sync + 'static {
    /// Writes `failure` as an error, saying `message` of it.
    fn error(&self, failure: &Failure, message: &str);
}

/// What telling the administrator is done with.
///
/// Its `Debug` writes out how often the administrator is told, and leaves out the addresses, which
/// are people's, and the ports it asks.
pub struct TellingTheAdministrator {
    /// Who is told, or nobody where the site has no administrator.
    pub administrator: Option<String>,
    /// The address the email is sent from: the site's own.
    pub from: String,
    /// How many minutes to wait between telling them. Never none, which would tell them of every
    /// request turned away, when the mail provider can least afford it; the TypeScript site's
    /// setting refuses it as it is read.
    pub interval_minutes: NonZeroU32,
    /// What writes the email.
    pub writer: Arc<dyn EmailWriter>,
    /// What sends it.
    pub sender: Arc<dyn EmailSender>,
}

impl fmt::Debug for TellingTheAdministrator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TellingTheAdministrator")
            .field("interval_minutes", &self.interval_minutes)
            .finish_non_exhaustive()
    }
}

/// Tells the administrator of each request that found the database gone, if it is time, and
/// waits for what it has told when asked to. Shared by every request, since what it counts is
/// across them all.
///
/// Its `Debug` writes out its name alone, since what it holds is when it last told and what it
/// tells with.
pub struct DatabaseOutage {
    telling: Arc<TellingTheAdministrator>,
    // The moment of the request the administrator was last told of, as milliseconds since 1970.
    told_at: Mutex<Option<i64>>,
    // How many emails are being written or sent, which a wait waits to see come to nothing.
    // Counted rather than kept as the tasks' handles, since a handle can be waited on by one
    // caller only: a second would find nothing to wait on, and a caller that gave up waiting
    // would take the handles it held with it, leaving the next to return while they still ran.
    sending: Arc<watch::Sender<usize>>,
}

impl fmt::Debug for DatabaseOutage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DatabaseOutage")
            .finish_non_exhaustive()
    }
}

// One email being written or sent, counted for as long as this is held. Let go of however the
// task ends, so that one that panicked is not waited on for ever. Shared with the error report
// (error_report.rs), which waits on what it sends the same way.
pub(crate) struct Sending(Arc<watch::Sender<usize>>);

impl Sending {
    pub(crate) fn begun(count: &Arc<watch::Sender<usize>>) -> Self {
        count.send_modify(|count| *count += 1);
        Self(Arc::clone(count))
    }
}

impl Drop for Sending {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

impl DatabaseOutage {
    /// What tells the administrator with `telling`, having told them of nothing yet.
    #[must_use]
    pub fn new(telling: TellingTheAdministrator) -> Self {
        Self {
            telling: Arc::new(telling),
            told_at: Mutex::new(None),
            sending: Arc::new(watch::Sender::new(0)),
        }
    }

    /// Tells the administrator of the request with `extensions`, if it is time, logging to `log`
    /// whatever goes wrong.
    ///
    /// Does not wait: the email is written and sent on a task of its own, so that a mail provider
    /// that is slow or hanging cannot hold up the answer the reader is owed, which is the very
    /// thing the site is trying to give quickly.
    pub fn tell(&self, extensions: &Extensions, log: Arc<dyn Log>) {
        // A request whose moment was never stamped, because the site was put together without
        // the stamping over the route that found the database gone, is still owed its answer, so
        // it is logged rather than refused. It has no moment to count from, so it counts as
        // nothing.
        let Some(requested_at) = extensions.get::<RequestedAt>().copied() else {
            log.error(
                &Failure::from("The request was never stamped with the moment it arrived."),
                COULD_NOT_TELL,
            );
            return;
        };
        // After the stamp is looked for, so that a site with no administrator still logs a
        // request it was put together to leave unstamped.
        let Some(administrator) = self.telling.administrator.clone() else {
            return;
        };
        // Everything that answers a request runs on the site's runtime, so there is one. Asked
        // rather than assumed all the same, since spawning without one panics, and a panic here
        // would cost the reader the answer this is beside. A site put together so that there is
        // none is a mistake in the putting together, like a request never stamped, and is
        // treated as that one is: logged with every request, and counted as nothing, so that it
        // is not quiet for an interval at a time. After the administrator is looked for, since
        // where there is nobody to tell nothing would be spawned. No scenario makes it, since
        // every scenario runs on a runtime as the site does.
        let Ok(runtime) = Handle::try_current() else {
            log.error(
                &Failure::from("There is no runtime to send the email on."),
                COULD_NOT_TELL,
            );
            return;
        };
        let at = requested_at.moment();
        if !self.time_to_tell(at.to_millis()) {
            return;
        }
        // Read before the task is spawned, since the request's extensions are not the task's to
        // keep. Read from the extension itself rather than through `served_as_of`, which panics
        // on a request placed on no website: that is a failure to write, logged once it is
        // counted, and not a reason to lose the reader's answer.
        let served_as = extensions.get::<Placed>().map(|placed| placed.served_as);

        let telling = Arc::clone(&self.telling);
        let sending = Sending::begun(&self.sending);
        let sent = runtime.spawn(async move { send(&telling, administrator, served_as, at).await });
        // Watched from a task of its own, so that a writer or a sender that panics is logged as
        // any other failure is, rather than only where the runtime writes a panic.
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

    // Whether a request stamped `now` is to tell, and if it is, counting it as told, under the one
    // lock: so that requests turned away at the same moment tell once between them.
    fn time_to_tell(&self, now: i64) -> bool {
        let mut told_at = self.told_at.lock().unwrap_or_else(PoisonError::into_inner);
        // Within the interval either side of the last telling, so that two requests stamped a
        // moment apart and out of order tell once, and a stamp far in the future does not silence
        // the site for as long as it is ahead: the next request, being more than an interval
        // before it, tells and begins again from its own moment.
        let interval = u64::from(self.telling.interval_minutes.get()) * A_MINUTE_IN_MILLISECONDS;
        if told_at.is_some_and(|last| now.abs_diff(last) < interval) {
            return false;
        }
        *told_at = Some(now);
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

async fn send(
    telling: &TellingTheAdministrator,
    administrator: String,
    served_as: Option<Website>,
    at: ReadOnlyDate,
) -> Result<(), Failure> {
    let served_as = served_as.ok_or("The request was never placed on a website.")?;
    let written = telling.writer.write(&EmailToWrite {
        kind: "Email.DatabaseUnreachable".to_owned(),
        // The site's own language: the administrator reads what the site is written in, not
        // whatever the reader who was turned away asked for.
        language: "en".to_owned(),
        // The website the request that found it out was served as: the site is the one server,
        // and the administrator is told as it is called there.
        website: served_as.host().to_owned(),
        fill: BTreeMap::from([
            ("when".to_owned(), at.to_iso_string()),
            ("minutes".to_owned(), telling.interval_minutes.to_string()),
        ]),
    })?;
    telling
        .sender
        .send(
            OutgoingEmail {
                to: administrator,
                from: telling.from.clone(),
                reply_to: None,
                subject: written.subject,
                body: written.body,
            },
            at,
        )
        .await
}
