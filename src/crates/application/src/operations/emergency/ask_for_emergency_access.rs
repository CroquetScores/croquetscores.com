//! Asking the people who hold the site's passwords to hand them over: what somebody who has come to
//! take the site over says of who they are and why.
//!
//! It names the account that asks, so that the people asked are told who is asking, and nobody
//! without one can send it. Not being signed in is refused where the command is made, with the
//! code every command's own rules use for it, rather than left for the handler to find an account
//! missing: a command that cannot say who asked is a mistake in what made it.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::moments::{A_DAY, AN_HOUR, shifted_by};
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;

/// Asking for emergency access, with `message`.
#[derive(Debug)]
pub struct AskForEmergencyAccess {
    stamp: Stamp,
    /// What was said, as it was typed.
    pub message: String,
    /// The host of the website it was asked on, which says what the email calls the site.
    pub website: String,
}

impl AskForEmergencyAccess {
    /// An asking made at `requested_at` by `requested_by`.
    ///
    /// # Errors
    ///
    /// `Command.RequestedByMissing` where nobody signed in asked.
    pub fn new(
        message: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
        requested_by: Option<AccountId>,
    ) -> Result<Self, Refused> {
        let stamp = Stamp::new(requested_at, requested_by);
        if stamp.requested_by().is_none() {
            return Err(Refused::new(
                "Command.RequestedByMissing",
                "Asking for emergency access has to say who asked.",
            ));
        }
        Ok(Self {
            stamp,
            message: message.into(),
            website: website.into(),
        })
    }
}

impl Command for AskForEmergencyAccess {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The most characters a message may have, once trimmed.
pub const MOST_CHARACTERS: usize = 2000;

/// How long an account waits before it may ask again. The two people asked may be slow to answer,
/// away, or grieving, and asking again before they have had time only doubles what they have to
/// read: a message with a slip in it is put right by answering the one already sent.
pub const HOURS_BETWEEN_ASKINGS: i64 = 48;

/// The kind of email each of the people asked is sent.
pub const EMERGENCY_ACCESS_ASKED: &str = "Email.EmergencyAccessAsked";

// How long ago an account was begun, in the one unit a reader takes in at a glance: days for the
// first month, then months, then years. The people asked read it to judge whether an account is
// new, so more precision is not wanted.
fn age_of(began: Option<ReadOnlyDate>, now: ReadOnlyDate) -> String {
    let Some(began) = began else {
        return "brought over by the import, and how long ago is not known".to_owned();
    };
    let days = (now.to_millis() - began.to_millis()).div_euclid(A_DAY);
    let counted =
        |count: i64, unit: &str| format!("{count} {unit}{} ago", if count == 1 { "" } else { "s" });
    if days < 1 {
        "less than a day ago".to_owned()
    } else if days < 31 {
        counted(days, "day")
    } else if days < 365 {
        // At most 11, so that the last days of a year are not "12 months".
        counted((days / 30).min(11), "month")
    } else {
        counted(days / 365, "year")
    }
}

/// What asking for emergency access is done by.
pub struct AskForEmergencyAccessHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    contacts: Vec<String>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AskForEmergencyAccessHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskForEmergencyAccessHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AskForEmergencyAccessHandler<E> {
    /// Asking `contacts`, the addresses of the people asked. They are a setting and nothing in the
    /// code, because the code is public and they are not meant to be.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        queue: Arc<dyn EmailQueue>,
        written: Arc<dyn EmailsWritten>,
        contacts: Vec<String>,
    ) -> Self {
        Self {
            accounts,
            queue,
            written,
            contacts,
        }
    }
}

/// Emailing each of the people who hold the site's passwords what somebody said when they asked
/// for them.
///
/// Counted where every email is counted, once for each asking and not once for each person
/// emailed, and with the account held until this transaction ends, so that two askings at once
/// from one account are sent once between them.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AskForEmergencyAccessHandler<E> {
    type Command = AskForEmergencyAccess;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` does, as it says an implementation may. Where a moment it moves is
    /// moved further from the start of 1970 than a moment can be, as `shifted_by` says, which no
    /// length the application moves by comes near. Otherwise never in practice: only where
    /// `Account::email_address` does, and it says why it does not.
    async fn handle(&self, command: &AskForEmergencyAccess) -> Result<(), Failure> {
        let refused = |code: &'static str, words: &'static str| -> Failure {
            Box::new(Refused::new(code, words))
        };
        let message = command.message.trim();
        if message.is_empty() {
            return Err(refused(
                "EmergencyAccess.MessageMissing",
                "Nothing was said.",
            ));
        }
        // Characters and not bytes, so that what is counted is what the people asked read.
        if message.chars().count() > MOST_CHARACTERS {
            return Err(refused(
                "EmergencyAccess.MessageTooLong",
                "More than the most characters were said.",
            ));
        }
        if self.contacts.is_empty() {
            return Err(refused(
                "EmergencyAccess.NoContacts",
                "The site has nobody to ask.",
            ));
        }

        // Made sure of by the command, which refuses to be made without one.
        let asking = command
            .stamp()
            .requested_by()
            .ok_or("An asking for emergency access names no account.")?;
        let at = command.stamp().requested_at();
        let account = self.accounts.load(asking).await?;
        let Some((account, name)) = account.as_ref().and_then(|account| {
            let name = account.name()?;
            (!account.forgotten() && account.confirmed()).then_some((account, name))
        }) else {
            return Err(refused(
                "EmergencyAccess.NoSuchAccount",
                "The account that asked cannot be found.",
            ));
        };

        // After the account is known, so that one that cannot ask at all is told so and not told
        // to wait two days and be refused again.
        let whom = WrittenTo::EmergencyAccessBy(asking.clone());
        let since = shifted_by(at, -HOURS_BETWEEN_ASKINGS * AN_HOUR);
        if self.written.count_since(&whom, since).await? > 0 {
            return Err(refused(
                "EmergencyAccess.TooSoon",
                "This account has asked lately.",
            ));
        }

        let fill: BTreeMap<String, String> = [
            ("message", message.to_owned()),
            ("senderName", name.as_str().to_owned()),
            (
                "senderEmailAddress",
                account.email_address().as_str().to_owned(),
            ),
            ("when", at.to_iso_string()),
            ("accountAge", age_of(account.registered_at(), at)),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
        for contact in &self.contacts {
            self.queue
                .queue(EmailToQueue {
                    kind: EMERGENCY_ACCESS_ASKED.to_owned(),
                    to: contact.clone(),
                    // The sender's account, so that an account forgotten before this is sent is not
                    // told to anybody: what is said here is theirs.
                    account: Some(asking.clone()),
                    reply_to: Some(account.email_address().as_str().to_owned()),
                    // The site's own language: the people asked read what the site is written in,
                    // not whatever the sender's browser asked for.
                    language: "en".to_owned(),
                    website: command.website.clone(),
                    fill: fill.clone(),
                    link_works_until: None,
                    queued_at: at,
                })
                .await?;
        }
        self.written.record(&whom, EMERGENCY_ACCESS_ASKED, at).await
    }
}
