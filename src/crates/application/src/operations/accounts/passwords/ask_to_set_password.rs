//! Asking for a link to set a password on an account that has none: the account the reader is
//! signed in to, and the language and website to write to it from.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can have another account's owner sent the link. The link goes to the account's own address,
//! and setting the password with it is setting a new password.
//!
//! It carries a request id, as sending the confirmation link again does, so that an asking sent
//! twice because its answer was lost sends one email rather than two.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::moments::{AN_HOUR, shifted_by};
use crate::operations::accounts::passwords::set_new_password_links::SET_NEW_PASSWORD_LINK_HOURS;
use crate::operations::accounts::registering::emails_an_hour::inbox_is_full;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

// The email sent: its own, saying the account has no password and that the link sets one, rather
// than the forgot password email, which says a password was forgotten.
const SET_PASSWORD: &str = "Email.SetPassword";

/// Asking for a link to set a password on `account`.
#[derive(Debug)]
pub struct AskToSetPassword {
    stamp: Stamp,
    request_id: String,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The language to write to it in: one the site speaks, chosen by the web layer from what the
    /// reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl AskToSetPassword {
    /// An asking with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `AskToSetPassword.RequestIdMissing` where there is no request id, for the reason a
    /// registration without one is refused.
    pub fn new(
        request_id: &str,
        account: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Result<Self, Refused> {
        let stamp = Stamp::new(requested_at, None);
        if request_id.trim().is_empty() {
            return Err(Refused::new(
                "AskToSetPassword.RequestIdMissing",
                "Asking to set a password has to carry the id of the request it was sent in.",
            ));
        }
        Ok(Self {
            stamp,
            request_id: request_id.to_owned(),
            account: account.into(),
            language: language.into(),
            website: website.into(),
        })
    }

    /// The id whoever asked gave the request.
    #[must_use]
    pub fn request_id(&self) -> &str {
        &self.request_id
    }
}

impl Command for AskToSetPassword {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What asking to set a password is done by.
pub struct AskToSetPasswordHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    handled: Arc<dyn HandledRequests>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AskToSetPasswordHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskToSetPasswordHandler")
            .finish_non_exhaustive()
    }
}

/// What asking to set a password is done with.
pub struct AskingToSetPasswordWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// Where emails wait to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// The record of emails written.
    pub written: Arc<dyn EmailsWritten>,
    /// The requests already carried out.
    pub handled: Arc<dyn HandledRequests>,
    /// What makes links.
    pub links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AskingToSetPasswordWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskingToSetPasswordWith")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AskToSetPasswordHandler<E> {
    /// Asking to set a password, done with `with`.
    #[must_use]
    pub fn new(with: AskingToSetPasswordWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            queue: with.queue,
            written: with.written,
            handled: with.handled,
            links: with.links,
        }
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

/// Asking for a link to set a password: an email of its own, carrying the link a way back in
/// carries, to the account's own address.
///
/// Nothing about the account changes. An account that has a password is refused, since what its
/// reader wants is to change it. An account already forgotten, or one the store has never heard
/// of, is sent nothing: the reader signed in to it is signed in to nothing, and there is no address
/// to write to. Nor is one whose address nobody has confirmed, which nobody can be signed in to,
/// and which the link would give a password before anybody had shown its address is theirs.
///
/// It counts toward the emails an address may be sent in an hour, with every other email asked for
/// with an address, since all of them fill the same inbox; past the limit it sends nothing, and
/// answers as it always does.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AskToSetPasswordHandler<E> {
    type Command = AskToSetPassword;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `Links::make` does, as each says an implementation may. Where a
    /// moment it moves is moved further from the start of 1970 than a moment can be, as
    /// `shifted_by` says, which no length the application moves by comes near. Otherwise never in
    /// practice: only where `Account::email_address` does, and it says why it does not.
    async fn handle(&self, command: &AskToSetPassword) -> Result<(), Failure> {
        // Asked first, since the email is written from the website and its link points there.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            refused(
                failure.code(),
                "Setting a password was asked from a website that is not the site's.",
            )
        })?;
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            refused(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let Some(account) = self
            .accounts
            .load(&id)
            .await?
            .filter(|account| account.confirmed() && !account.forgotten())
        else {
            return Ok(());
        };
        if account.password_hash().is_some() {
            return Err(refused(
                "AskToSetPassword.HasPassword",
                "The account has a password already.",
            ));
        }

        // Claimed once the asking is known to be one that sends, so that an asking sent twice
        // because its answer was lost sends one email rather than two. Remembered together with
        // the account, as sending the link to confirm an address again is, so that an id another
        // kind of request claimed, or one claimed for another account, is not taken for this
        // asking: the id is whatever the address the form was sent to says.
        let at = command.stamp().requested_at();
        let asked = format!(
            "ask-to-set-password:{}#{}",
            id.value(),
            command.request_id()
        );
        if !self.handled.claim(&asked, at).await? {
            return Ok(());
        }

        // Counting holds the account until this transaction ends.
        let whom = WrittenTo::Account(id.clone());
        if inbox_is_full(self.written.as_ref(), &whom, at).await? {
            return Ok(());
        }

        let until = shifted_by(at, SET_NEW_PASSWORD_LINK_HOURS * AN_HOUR);
        let link = self
            .links
            .make(website, LinkPurpose::SetNewPassword, &id, until, None)?;
        self.queue
            .queue(EmailToQueue {
                kind: SET_PASSWORD.to_owned(),
                to: account.email_address().as_str().to_owned(),
                account: Some(id),
                reply_to: None,
                language: command.language.clone(),
                // As the site spells its host, so that the email is written for the website its
                // link was made for.
                website: website.host().to_owned(),
                fill: BTreeMap::from([("link".to_owned(), link)]),
                link_works_until: Some(until),
                queued_at: at,
            })
            .await?;
        self.written.record(&whom, SET_PASSWORD, at).await
    }
}
