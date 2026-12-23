//! The application the web crate's scenarios stand up, in `support/application.rs`: what keeps what
//! was logged and emailed, in place of the log and the mail server.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::ports::logs::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_web::alerts::database_outage::DatabaseOutage;
use croquetscores_web::alerts::error_report::EmailedErrorReport;
use croquetscores_web::serving::errors::Logger;
use serde_json::Value;
use std::future::pending;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// A line the site logged: how severe it was, what it said, and what it carried. Not every
/// feature that builds the application asks what was logged, nor all of what a line holds.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Logged {
    /// How severe it was.
    pub severity: Severity,
    /// What it said.
    pub message: String,
    /// What it carried.
    pub details: Value,
}

/// What the site logs, kept for the scenario to ask of, rather than written where the server's
/// logger writes.
#[derive(Clone, Default)]
pub(super) struct Kept(pub(super) Arc<Mutex<Vec<Logged>>>);

impl Logger for Kept {
    /// Keeps the line for the scenario to ask of.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the log.
    fn write(&self, severity: Severity, message: &str, details: Value) {
        self.0.lock().expect("the log").push(Logged {
            severity,
            message: message.to_owned(),
            details,
        });
    }
}

/// Sends nothing anywhere: it keeps what it is handed, as the site's sender would have sent it,
/// fails while a scenario says emails cannot be sent, and never finishes while it says they are
/// held up.
#[derive(Default)]
pub(super) struct KeptEmails {
    pub(super) sent: Mutex<Vec<OutgoingEmail>>,
    pub(super) failing: AtomicBool,
    pub(super) held: AtomicBool,
}

#[async_trait]
impl EmailSender for KeptEmails {
    /// Keeps `email`, unless the scenario has said that emails fail or are held up.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the emails kept.
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        // Held for good: what is held is a mail provider that does not answer, and a scenario
        // about it is about the reader being answered all the same, so nothing waits for it.
        if self.held.load(Ordering::SeqCst) {
            pending::<()>().await;
        }
        if self.failing.load(Ordering::SeqCst) {
            return Err("The stand-in sender was told to fail.".into());
        }
        self.sent.lock().expect("the emails").push(email);
        Ok(())
    }
}

/// What tells the administrator, as the site was put together with it, which is what a scenario
/// waits on before it asks what was sent.
pub(super) struct Telling {
    pub(super) failures: Arc<EmailedErrorReport>,
    pub(super) outage: Arc<DatabaseOutage>,
}
