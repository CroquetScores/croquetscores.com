//! Asking to move an account to another email address: the account the reader is signed in to, the
//! address to move it to, the password it has now, and the language and website to write to the new
//! address in and from.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can move another account.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::moments::{AN_HOUR, shifted_by};
use crate::operations::accounts::email_address::moving_links::MOVING_LINK_WORKS_FOR_HOURS;
use crate::operations::accounts::profile::accounts_by_address::FindsAccountByAddress;
use crate::operations::accounts::registering::emails_an_hour::inboxes_are_full;
use crate::ports::accounts::password_hasher::PasswordHasher;
use crate::ports::email::email_address_hasher::EmailAddressHasher;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

// The emails asking sends to the new address: a link to confirm the move, or word that the address
// has an account already.
const CONFIRM_NEW_EMAIL_ADDRESS: &str = "Email.ConfirmNewEmailAddress";
const ALREADY_HAS_AN_ACCOUNT: &str = "Email.AlreadyHasAnAccount";

/// Asking to move `account` to `email_address`, with the password it has now. Its `Debug` leaves
/// the password out, since it must not be written anywhere a request is, and the address, which
/// is the person's own.
pub struct AskToChangeEmailAddress {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The address to move it to, as it was typed.
    pub email_address: String,
    /// The password the account has now, as it was typed.
    pub password: String,
    /// The language to write to the new address in: one the site speaks, chosen by the web layer
    /// from what the reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl std::fmt::Debug for AskToChangeEmailAddress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskToChangeEmailAddress")
            .field("stamp", &self.stamp)
            .field("account", &self.account)
            .field("language", &self.language)
            .field("website", &self.website)
            .finish_non_exhaustive()
    }
}

impl AskToChangeEmailAddress {
    /// An asking to move, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        email_address: impl Into<String>,
        password: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            email_address: email_address.into(),
            password: password.into(),
            language: language.into(),
            website: website.into(),
        }
    }
}

impl Command for AskToChangeEmailAddress {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What an asking to move must carry, asked on the way in: an address the rules registering asks
/// allow, since it is an address an account will be at. Whether it is the account's own already
/// needs the account, and is the handler's.
#[derive(Debug, Default)]
pub struct AskToChangeEmailAddressValidator;

impl CommandValidator for AskToChangeEmailAddressValidator {
    type Command = AskToChangeEmailAddress;

    fn validate(&self, command: &AskToChangeEmailAddress) -> Vec<BrokenRule> {
        match EmailAddress::new(&command.email_address) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["emailAddress".into()],
            }],
        }
    }
}

/// What asking to move is done by.
pub struct AskToChangeEmailAddressHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn FindsAccountByAddress>,
    addresses: Arc<dyn EmailAddressHasher>,
    passwords: Arc<dyn PasswordHasher>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AskToChangeEmailAddressHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskToChangeEmailAddressHandler")
            .finish_non_exhaustive()
    }
}

/// What asking to move is done with.
pub struct AskingToMoveWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// The accounts found by their address, which the new address is looked up in.
    pub by_address: Arc<dyn FindsAccountByAddress>,
    /// What hashes an address, which an address with no account is counted by.
    pub addresses: Arc<dyn EmailAddressHasher>,
    /// What checks the password the account has now.
    pub passwords: Arc<dyn PasswordHasher>,
    /// Where emails wait to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// The record of emails written.
    pub written: Arc<dyn EmailsWritten>,
    /// What makes links.
    pub links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AskingToMoveWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AskingToMoveWith")
            .finish_non_exhaustive()
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

fn wrong_password() -> Failure {
    refused(
        "ChangeEmailAddress.WrongPassword",
        "That is not the password the account has now.",
    )
}

// A reference for an asking, which the link sent for it carries in place of the address: a fresh
// id's, which nothing else has.
fn a_reference() -> String {
    AccountId::mint().uuid().to_owned()
}

impl<E: EventStore<Event = Event>> AskToChangeEmailAddressHandler<E> {
    /// Asking to move, done with `with`.
    #[must_use]
    pub fn new(with: AskingToMoveWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            by_address: with.by_address,
            addresses: with.addresses,
            passwords: with.passwords,
            queue: with.queue,
            written: with.written,
            links: with.links,
        }
    }

    // The account, where the password given is the one it has now. A reader signed in to an
    // account the store has never heard of, or one forgotten since, has no password to give:
    // refused as a wrong one is. So is every password given for an account that has none.
    async fn account_whose_password_is(
        &self,
        command: &AskToChangeEmailAddress,
        id: &AccountId,
    ) -> Result<Account, Failure> {
        let account = self
            .accounts
            .load(id)
            .await?
            .filter(|account| !account.forgotten())
            .ok_or_else(wrong_password)?;
        let checked = self
            .passwords
            .check(trim(&command.password), account.password_hash())
            .await?;
        if !checked.matches {
            return Err(wrong_password());
        }
        Ok(account)
    }

    // Queues `kind` to `to`, about `account` where there is one, so that it is sealed with the
    // account's key and goes with it if it is forgotten, and carrying `link` where there is one.
    async fn queue(
        &self,
        command: &AskToChangeEmailAddress,
        kind: &str,
        to: &EmailAddress,
        account: Option<AccountId>,
        link: Option<(String, ReadOnlyDate)>,
        website: Website,
    ) -> Result<(), Failure> {
        let until = link.as_ref().map(|(_, until)| *until);
        let fill = link.map_or_else(Default::default, |(link, _)| {
            BTreeMap::from([("link".to_owned(), link)])
        });
        self.queue
            .queue(EmailToQueue {
                kind: kind.to_owned(),
                to: to.as_str().to_owned(),
                account,
                reply_to: None,
                language: command.language.clone(),
                website: website.host().to_owned(),
                fill,
                link_works_until: until,
                queued_at: command.stamp().requested_at(),
            })
            .await
    }
}

/// Asking to move the account the reader is signed in to, to another address.
///
/// The password the account has now is checked first, as signing in checks it, and nothing is sent
/// without it. The address the account has already, however it is written, is refused, since there
/// is nowhere to move it.
///
/// It moves nothing. An address with no account is sent a link to confirm the move, and the asking
/// is recorded on the account with the reference the link carries, so that the link names its
/// asking without the address written into it. An address that has an account already is sent an
/// email saying so, at the address as its account has it, and nothing is recorded. Either way it
/// answers the same, so that which addresses have accounts is not found out by asking to move to
/// them. The two do different work: only a reader who knows the account's password gets that far,
/// and the check of it, slow on purpose and differing by more from one asking to the next than the
/// two differ, is over before either begins.
///
/// The new address is one the reader typed, and need not be theirs, so what is written to it is
/// counted as every other email the site writes to somebody is: by the address and by its account
/// between them, since both are the one inbox. Past the limit nothing is sent or recorded, and it
/// answers the same, so that knowing one's own password is not a way to fill somebody else's inbox.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AskToChangeEmailAddressHandler<E> {
    type Command = AskToChangeEmailAddress;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash`, `EmailQueue::queue`, `EventStore::append_events` or
    /// `Links::make` does, as each says an implementation may. Where a moment it moves is moved
    /// further from the start of 1970 than a moment can be, as `shifted_by` says, which no length
    /// the application moves by comes near. Otherwise never in practice: only where
    /// `Account::email_address` or `Account::ask_to_change_email_address` does, and each says why
    /// it does not.
    async fn handle(&self, command: &AskToChangeEmailAddress) -> Result<(), Failure> {
        // Asked first, since whatever is written is written from the website.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "Moving an account was asked from a website that is not the site's.",
            )
        })?;
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let mut account = self.account_whose_password_is(command, &id).await?;

        // Made from what the validator has already found sound, so it does not refuse here.
        let address = EmailAddress::new(&command.email_address).map_err(as_refusal)?;
        if address == *account.email_address() {
            return Err(refused(
                "ChangeEmailAddress.Unchanged",
                "The account is at that address already.",
            ));
        }

        // Counting holds whoever is counted until this transaction ends, so that askings sent at
        // once cannot each count before any has recorded.
        let at = command.stamp().requested_at();
        let found = self.by_address.find(&address).await?;
        // Forgotten after it was found by its address: an address with no account, as it would be
        // had it been looked for a moment later.
        let holder = match &found {
            Some(found) => self
                .accounts
                .load(found)
                .await?
                .filter(|holder| !holder.forgotten()),
            None => None,
        };
        let by_address = WrittenTo::EmailAddressHash(self.addresses.hash(&address));
        let by_account = holder
            .as_ref()
            .map(|holder| WrittenTo::Account(holder.id().clone()));
        let mut whoms = vec![&by_address];
        whoms.extend(by_account.as_ref());
        if inboxes_are_full(self.written.as_ref(), &whoms, at).await? {
            return Ok(());
        }
        let whom = by_account.as_ref().unwrap_or(&by_address);

        // Written to the address as the account has it rather than as the reader typed it, since a
        // mail host may deliver the two casings to different mailboxes.
        if let Some(holder) = holder {
            self.queue(
                command,
                ALREADY_HAS_AN_ACCOUNT,
                holder.email_address(),
                Some(holder.id().clone()),
                None,
                website,
            )
            .await?;
            return self.written.record(whom, ALREADY_HAS_AN_ACCOUNT, at).await;
        }

        let reference = a_reference();
        account
            .ask_to_change_email_address(&address, &reference, at)
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;

        let until = shifted_by(at, MOVING_LINK_WORKS_FOR_HOURS * AN_HOUR);
        let link = self.links.make(
            website,
            LinkPurpose::ChangeEmailAddress,
            &id,
            until,
            Some(&reference),
        )?;
        self.queue(
            command,
            CONFIRM_NEW_EMAIL_ADDRESS,
            &address,
            Some(id),
            Some((link, until)),
            website,
        )
        .await?;
        self.written
            .record(whom, CONFIRM_NEW_EMAIL_ADDRESS, at)
            .await
    }
}
