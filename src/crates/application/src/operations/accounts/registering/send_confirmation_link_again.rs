//! Asking for the link that confirms an account's email address to be sent again: which account,
//! and the language and website to write to it from.
//!
//! It names the account rather than an address, and the link goes to the address the account
//! holds, so that nothing anybody asks with can send the link anywhere else. Whoever may ask is the
//! web layer's to see to: they hold a link the site made for that account, which is what says the
//! account is theirs to ask about.
//!
//! It carries a request id, as registering does, so that an asking sent twice because its answer
//! was lost sends one email rather than two.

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
use crate::operations::accounts::registering::confirmation_links::{
    CONFIRM_ADDRESS_AGAIN, CONFIRMATION_LINK_WORKS_FOR_HOURS,
};
use crate::operations::accounts::registering::emails_an_hour::inbox_is_full;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// Asking for the link to be sent again to `account`.
#[derive(Debug)]
pub struct SendConfirmationLinkAgain {
    stamp: Stamp,
    request_id: String,
    /// The account, as its id is written.
    pub account: String,
    /// The language to write to it in: one the site speaks, chosen by the web layer from what the
    /// reader's page is in, as registering's is, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl SendConfirmationLinkAgain {
    /// An asking with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `SendConfirmationLinkAgain.RequestIdMissing` where there is no request id, for the reason a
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
                "SendConfirmationLinkAgain.RequestIdMissing",
                "Asking for the link again has to carry the id of the request it was sent in.",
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

impl Command for SendConfirmationLinkAgain {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What sending the link again is done by.
pub struct SendConfirmationLinkAgainHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    handled: Arc<dyn HandledRequests>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SendConfirmationLinkAgainHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendConfirmationLinkAgainHandler")
            .finish_non_exhaustive()
    }
}

/// What sending the link again is done with.
pub struct SendingAgainWith<E: EventStore<Event = Event>> {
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

impl<E: EventStore<Event = Event>> std::fmt::Debug for SendingAgainWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendingAgainWith")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> SendConfirmationLinkAgainHandler<E> {
    /// Sending the link again, done with `with`.
    #[must_use]
    pub fn new(with: SendingAgainWith<E>) -> Self {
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

/// Sending the link that confirms an account's email address again.
///
/// Nothing about the account changes: a link sent is not something the account records, since an
/// email written to an address by somebody who is not its owner is not a fact about the person. So
/// this queues an email and counts it, and that is all.
///
/// The limit is counted with registering's, because both fill the one inbox, and counting holds the
/// account until this transaction ends, so that two askings at once are counted one after the
/// other rather than both finding the account under its limit.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for SendConfirmationLinkAgainHandler<E> {
    type Command = SendConfirmationLinkAgain;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `Links::make` does, as each says an implementation may. Where a
    /// moment it moves is moved further from the start of 1970 than a moment can be, as
    /// `shifted_by` says, which no length the application moves by comes near. Otherwise never in
    /// practice: only where `Account::email_address` does, and it says why it does not.
    async fn handle(&self, command: &SendConfirmationLinkAgain) -> Result<(), Failure> {
        // Asked first, since the email is written from the website and its link points there.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            refused(
                failure.code(),
                "Sending the link again was asked from a website that is not the site's.",
            )
        })?;
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            refused(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        // Claimed before anything else is done, so that an asking sent twice because its answer
        // was lost sends one email rather than two. Remembered as the request id together with the
        // account, so that it is a retry only of an asking for that same account: the id is
        // whatever the address the button was pressed on says, and one claimed by an asking for
        // another account must not pass for this one. The account is read first so that what is
        // remembered is an account's id and nothing longer.
        let at = command.stamp().requested_at();
        let asked = format!(
            "send-confirmation-link-again:{}#{}",
            id.value(),
            command.request_id()
        );
        if !self.handled.claim(&asked, at).await? {
            return Ok(());
        }
        let Some(account) = self.accounts.load(&id).await? else {
            return Err(refused(
                "Account.NotFound",
                "There is no account of that id.",
            ));
        };
        if account.forgotten() {
            return Err(refused(
                "Account.Forgotten",
                "The account has been forgotten.",
            ));
        }
        if account.confirmed() {
            return Err(refused(
                "Account.AlreadyConfirmed",
                "The account's email address is already confirmed.",
            ));
        }

        let whom = WrittenTo::Account(id.clone());
        if inbox_is_full(self.written.as_ref(), &whom, at).await? {
            return Err(refused(
                "EmailsWritten.TooManyLately",
                "The account has been written to as often as it is to be this hour.",
            ));
        }

        let until = shifted_by(at, CONFIRMATION_LINK_WORKS_FOR_HOURS * AN_HOUR);
        let link = self
            .links
            .make(website, LinkPurpose::ConfirmEmailAddress, &id, until, None)?;
        // To the address the account holds, and never one given with the asking.
        self.queue
            .queue(EmailToQueue {
                kind: CONFIRM_ADDRESS_AGAIN.to_owned(),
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
        self.written.record(&whom, CONFIRM_ADDRESS_AGAIN, at).await
    }
}
