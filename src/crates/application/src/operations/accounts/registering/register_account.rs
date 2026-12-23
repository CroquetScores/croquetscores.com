//! Registering an account: asked for with an email address and nothing else, by nobody signed in.
//!
//! Whether the address already has an account must never show in the answer, so registering answers
//! the same whoever the address belongs to, and does the same slow things whoever it is. What
//! differs is only what is sent to the address, which only its owner reads: a new account is sent a
//! link to confirm it; an account not yet confirmed is sent the link again; and a confirmed account
//! is sent word that somebody tried to register with it. An account is sent at most three emails an
//! hour by registering.
//!
//! A registration carries the id whoever asked gave it, and one sent twice happens once.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::moments::{AN_HOUR, shifted_by};
use crate::operations::accounts::profile::accounts_by_address::ReservesAddress;
use crate::operations::accounts::registering::confirmation_links::{
    CONFIRM_ADDRESS_AGAIN, CONFIRMATION_LINK_WORKS_FOR_HOURS,
};
use crate::operations::accounts::registering::emails_an_hour::inbox_is_full;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::email::email_address_hasher::EmailAddressHasher;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// Asking for an account: an email address, and the language and website to write to it from.
#[derive(Debug)]
pub struct RegisterAccount {
    stamp: Stamp,
    request_id: String,
    /// The email address, as it was typed.
    pub email_address: String,
    /// The language to write to it in.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl RegisterAccount {
    /// A registration with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `RegisterAccount.RequestIdMissing` where there is no request id: a registration without one
    /// could be sent twice and registered twice, and the first sent with none would be remembered
    /// under that nothing. A mistake in the code making it, refused where it is made.
    pub fn new(
        request_id: &str,
        email_address: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Result<Self, Refused> {
        let stamp = Stamp::new(requested_at, None);
        if request_id.trim().is_empty() {
            return Err(Refused::new(
                "RegisterAccount.RequestIdMissing",
                "A registration has to carry the id of the request it was sent in.",
            ));
        }
        Ok(Self {
            stamp,
            request_id: request_id.to_owned(),
            email_address: email_address.into(),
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

impl Command for RegisterAccount {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The rules of a registration, which are its address's own.
#[derive(Debug, Default)]
pub struct RegisterAccountValidator;

impl CommandValidator for RegisterAccountValidator {
    type Command = RegisterAccount;

    fn validate(&self, command: &RegisterAccount) -> Vec<BrokenRule> {
        match EmailAddress::new(&command.email_address) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["emailAddress".into()],
            }],
        }
    }
}

// The kinds of email registering writes.
const CONFIRM_ADDRESS: &str = "Email.ConfirmAddress";
const ALREADY_REGISTERED: &str = "Email.AlreadyRegistered";

/// What registering is done by.
pub struct RegisterAccountHandler<E: EventStore<Event = croquetscores_domain::events::Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn ReservesAddress>,
    addresses: Arc<dyn EmailAddressHasher>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    handled: Arc<dyn HandledRequests>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = croquetscores_domain::events::Event>> std::fmt::Debug
    for RegisterAccountHandler<E>
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RegisterAccountHandler")
            .finish_non_exhaustive()
    }
}

/// What registering is done with.
pub struct RegisteringWith<E: EventStore<Event = croquetscores_domain::events::Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// The accounts found by their address, which an address is reserved in.
    pub by_address: Arc<dyn ReservesAddress>,
    /// What hashes an address for the account's events.
    pub addresses: Arc<dyn EmailAddressHasher>,
    /// Where emails wait to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// The record of emails written.
    pub written: Arc<dyn EmailsWritten>,
    /// The requests already carried out.
    pub handled: Arc<dyn HandledRequests>,
    /// What makes links.
    pub links: Arc<dyn Links>,
}

impl<E: EventStore<Event = croquetscores_domain::events::Event>> std::fmt::Debug
    for RegisteringWith<E>
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RegisteringWith")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = croquetscores_domain::events::Event>> RegisterAccountHandler<E> {
    /// Registering, done with `with`.
    #[must_use]
    pub fn new(with: RegisteringWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            by_address: with.by_address,
            addresses: with.addresses,
            queue: with.queue,
            written: with.written,
            handled: with.handled,
            links: with.links,
        }
    }

    async fn register_new(
        &self,
        command: &RegisterAccount,
        id: AccountId,
        address: &EmailAddress,
        website: Website,
    ) -> Result<(), Failure> {
        let mut account = Account::register(
            id.clone(),
            address,
            &self.addresses.hash(address),
            command.stamp().requested_at(),
        );
        self.accounts.save(&mut account).await?;
        self.write(command, website, &id, address.as_str(), CONFIRM_ADDRESS)
            .await
    }

    // The address belongs to an account already: it is sent the link again, or word that somebody
    // tried to register with it, unless it has been sent as much as it may be this hour.
    async fn write_to_the_account(
        &self,
        command: &RegisterAccount,
        id: AccountId,
        website: Website,
    ) -> Result<(), Failure> {
        let account = self
            .accounts
            .load(&id)
            .await?
            .ok_or_else(|| format!("The account {id} has no events."))?;
        let whom = WrittenTo::Account(id.clone());
        if inbox_is_full(self.written.as_ref(), &whom, command.stamp().requested_at()).await? {
            return Ok(());
        }
        let kind = if account.confirmed() {
            ALREADY_REGISTERED
        } else {
            CONFIRM_ADDRESS_AGAIN
        };
        // Sent to the address as the account was registered with it, not as this registration typed
        // it: a mail host may deliver the two casings to different mailboxes.
        self.write(
            command,
            website,
            &id,
            account.email_address().as_str(),
            kind,
        )
        .await
    }

    // Queued with the account, so that it goes with the account's key and is not sent if the account
    // is forgotten first, and recorded as written, for the limit.
    async fn write(
        &self,
        command: &RegisterAccount,
        website: Website,
        account: &AccountId,
        to: &str,
        kind: &str,
    ) -> Result<(), Failure> {
        let at = command.stamp().requested_at();
        let until = shifted_by(at, CONFIRMATION_LINK_WORKS_FOR_HOURS * AN_HOUR);
        let carries_a_link = kind != ALREADY_REGISTERED;
        let mut fill = BTreeMap::new();
        if carries_a_link {
            let link = self.links.make(
                website,
                LinkPurpose::ConfirmEmailAddress,
                account,
                until,
                None,
            )?;
            fill.insert("link".to_owned(), link);
        }
        self.queue
            .queue(EmailToQueue {
                kind: kind.to_owned(),
                to: to.to_owned(),
                account: Some(account.clone()),
                reply_to: None,
                language: command.language.clone(),
                // As the site spells its host, and not as the request did, so that the email is
                // written for the website its link was made for.
                website: website.host().to_owned(),
                fill,
                link_works_until: carries_a_link.then_some(until),
                queued_at: at,
            })
            .await?;
        self.written
            .record(&WrittenTo::Account(account.clone()), kind, at)
            .await
    }
}

#[async_trait]
impl<E: EventStore<Event = croquetscores_domain::events::Event>> CommandHandler
    for RegisterAccountHandler<E>
{
    type Command = RegisterAccount;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash`, `EmailQueue::queue`, `EventStore::append_events` or
    /// `Links::make` does, as each says an implementation may. Where a moment it moves is moved
    /// further from the start of 1970 than a moment can be, as `shifted_by` says, which no length
    /// the application moves by comes near. Otherwise never in practice: only where
    /// `Account::email_address` or `Account::register` does, and each says why it does not.
    async fn handle(&self, command: &RegisterAccount) -> Result<(), Failure> {
        // Asked of every registration before anything else, and not only of one that writes a link,
        // so that a website that is not the site's is refused whatever the address: refused for some
        // addresses and not others, it would say which addresses have accounts.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The registration came from a website that is not the site's.",
            )
        })?;
        // A registration sent again is answered as the first was: by doing nothing more. Remembered
        // as a registration's, so that an id another kind of request claimed is not taken for one:
        // the id is whatever the address the form was sent to says. The address is not in it,
        // because nothing has asked yet whether it is an address, and what is remembered is to stay
        // short.
        let asked = format!("register-account:{}", command.request_id());
        if !self
            .handled
            .claim(&asked, command.stamp().requested_at())
            .await?
        {
            return Ok(());
        }
        // Valid by now: the validation behaviour refused anything else before it got here.
        let address = EmailAddress::new(&command.email_address).map_err(as_refusal)?;
        let id = AccountId::mint();
        let holder = self.by_address.reserve(&address, &id).await?;
        if holder == id {
            return self.register_new(command, id, &address, website).await;
        }
        self.write_to_the_account(command, holder, website).await
    }
}
