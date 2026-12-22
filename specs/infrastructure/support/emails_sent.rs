//! The emails a script of the scenario's own has sent, as the features about the backup and the
//! export read them. Included by the steps of `cli/backup.feature` and
//! `cli/export_tournaments.feature`.
use std::sync::Mutex;

use croquetscores_infrastructure::cli::backup::EmailToSend;

/// The email sent last, of those `emails` holds.
///
/// # Panics
///
/// Where a lock on the emails sent has been poisoned by a panic while it was held, or where no
/// email was sent.
pub fn last_of(emails: &Mutex<Vec<EmailToSend>>) -> EmailToSend {
    emails
        .lock()
        .expect("the emails")
        .last()
        .cloned()
        .expect("No email was sent.")
}

/// The subject and the body of `email`, a line apart.
pub fn text_of(email: &EmailToSend) -> String {
    format!("{}\n{}", email.subject, email.body)
}
