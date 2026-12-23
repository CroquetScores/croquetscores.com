//! The steps of the features in `cli/export_tournaments/` that check the email the script sent the
//! administrator, or that it sent none.

use crate::emails_sent;

use super::{Export, export};
use crate::accounts::Accounts;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use cucumber::then;

impl Export {
    /// The email sent last.
    ///
    /// # Panics
    ///
    /// Where a lock on the emails sent has been poisoned by a panic while it was held, or where
    /// no email was sent.
    fn last_email(&self) -> EmailToSend {
        emails_sent::last_of(&self.script.emails)
    }

    /// The subject and the body of the email sent last.
    ///
    /// # Panics
    ///
    /// As `last_email` does: where no email was sent, or the lock on the emails has been poisoned.
    fn email_text(&self) -> String {
        emails_sent::text_of(&self.last_email())
    }
}

/// Asserts that the email sent last says `words`, in its subject or its body.
///
/// # Panics
///
/// Where the email sent last does not say `words`; where the export was not stood up behind the
/// world; and, as `Export::last_email` does, where no email was sent.
fn the_email_says(world: &Accounts, words: &str) {
    let text = export(world).email_text();
    assert!(text.contains(words), "The email says {text}");
}

/// Checks the email sent last was sent to `to`.
///
/// # Panics
///
/// Where it was sent to another address; or, as `Export::last_email` does, where no folder for the
/// export was made, no email was sent, or a lock on the emails has been poisoned by a panic while
/// it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email was sent to {string}")]
fn an_email_was_sent_to(world: &mut Accounts, to: String) {
    assert_eq!(export(world).last_email().to, to);
}

/// Checks the email sent last says the folder is not there.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the folder is not there")]
fn the_email_says_not_there(world: &mut Accounts) {
    the_email_says(world, "the folder is not there");
}

/// Checks the email sent last says the failure was pulling the folder.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was pulling the folder")]
fn the_email_says_not_pulled(world: &mut Accounts) {
    the_email_says(world, "The failure was pulling the folder.");
}

/// Checks the email sent last says the failure was writing a file.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was writing a file")]
fn the_email_says_writing_failed(world: &mut Accounts) {
    the_email_says(world, "The failure was writing a file.");
}

/// Checks the email sent last says the failure was pushing the folder.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was pushing the folder")]
fn the_email_says_pushing_failed(world: &mut Accounts) {
    the_email_says(world, "The failure was pushing the folder.");
}

/// Checks the email sent last says why, in the words `why`.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says why: {string}")]
fn the_email_says_why(world: &mut Accounts, why: String) {
    the_email_says(world, &format!("Why: {why}"));
}

/// Checks the subject of the email sent last is `subject`.
///
/// # Panics
///
/// Where it is another; or, as `Export::last_email` does, where no folder for the export was made,
/// no email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email subject is {string}")]
fn the_email_subject_is(world: &mut Accounts, subject: String) {
    assert_eq!(export(world).last_email().subject, subject);
}

/// Checks the email sent last does not say `text`, in its subject or its body.
///
/// # Panics
///
/// Where it does; or, as `Export::email_text` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email does not contain {string}")]
fn the_email_does_not_contain(world: &mut Accounts, text: String) {
    let said = export(world).email_text();
    assert!(!said.contains(&text), "The email says {said}");
}

/// Checks the script sent no email.
///
/// # Panics
///
/// Where it sent one; where no folder for the export was made; or where a lock on the emails has
/// been poisoned by a panic while it was held.
#[then(expr = "no email was sent")]
fn no_email_was_sent(world: &mut Accounts) {
    let emails = export(world)
        .script
        .emails
        .lock()
        .expect("the emails")
        .len();
    assert_eq!(emails, 0);
}
