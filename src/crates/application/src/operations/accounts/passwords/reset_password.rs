//! Asking for a way back in to an account: an email address, and the language and website to write
//! to it from.
//!
//! Asked for by nobody signed in, and answered with nothing: which addresses have accounts must not
//! be found out by asking, so what differs is only what is sent to the address, which only its
//! owner reads.
//!
//! It carries a request id, as registering does, so that an asking sent twice because its answer
//! was lost sends one email rather than two.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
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
use crate::moments::{A_DAY, AN_HOUR, shifted_by};
use crate::operations::accounts::passwords::set_new_password_links::SET_NEW_PASSWORD_LINK_HOURS;
use crate::operations::accounts::profile::accounts_by_address::FindsAccountByAddress;
use crate::operations::accounts::registering::confirmation_links::{
    CONFIRM_ADDRESS_AGAIN, CONFIRMATION_LINK_WORKS_FOR_HOURS,
};
use crate::operations::accounts::registering::emails_an_hour::inboxes_are_full;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::email::email_address_hasher::EmailAddressHasher;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// Asking for a way back in to the account at `email_address`.
#[derive(Debug)]
pub struct ResetPassword {
    stamp: Stamp,
    request_id: String,
    /// The email address, as it was typed.
    pub email_address: String,
    /// The language to write to it in: one the site speaks, chosen by the web layer from what the
    /// reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl ResetPassword {
    /// An asking with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `ResetPassword.RequestIdMissing` where there is no request id, for the reason a
    /// registration without one is refused.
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
                "ResetPassword.RequestIdMissing",
                "Asking for a way back in has to carry the id of the request it was sent in.",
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

impl Command for ResetPassword {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What an asking must carry: an address that is one.
///
/// Asking the address's rules says nothing about who has an account, since every address ever
/// typed is asked the same, and an address that is not one cannot be emailed at all, so whoever
/// typed it is owed the chance to fix it rather than a page that says an email is on its way to
/// nowhere.
#[derive(Debug, Default)]
pub struct ResetPasswordValidator;

impl CommandValidator for ResetPasswordValidator {
    type Command = ResetPassword;

    fn validate(&self, command: &ResetPassword) -> Vec<BrokenRule> {
        match EmailAddress::new(&command.email_address) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["emailAddress".into()],
            }],
        }
    }
}

// The kinds of email asking for a way back in sends, and what each carries: a link for some
// purpose, working for so many hours, or none. Said here once rather than worked out from the
// kind's name where it is queued, so that the next kind added has to say.
const SET_NEW_PASSWORD: &str = "Email.SetNewPassword";
const REGISTER_INSTEAD: &str = "Email.RegisterInstead";

// The most an address with no account is sent the link to register, a day and in all. Less than any
// inbox is sent an hour, because the person who reads it may never have asked, it says the same
// every time, and its link does not stop working.
const REGISTER_INSTEAD_A_DAY: u64 = 2;
const REGISTER_INSTEAD_IN_ALL: u64 = 10;

fn link_of(kind: &str) -> Option<(LinkPurpose, i64)> {
    match kind {
        SET_NEW_PASSWORD => Some((LinkPurpose::SetNewPassword, SET_NEW_PASSWORD_LINK_HOURS)),
        CONFIRM_ADDRESS_AGAIN => Some((
            LinkPurpose::ConfirmEmailAddress,
            CONFIRMATION_LINK_WORKS_FOR_HOURS,
        )),
        _ => None,
    }
}

/// What asking for a way back in is done by.
pub struct ResetPasswordHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn FindsAccountByAddress>,
    addresses: Arc<dyn EmailAddressHasher>,
    queue: Arc<dyn EmailQueue>,
    written: Arc<dyn EmailsWritten>,
    handled: Arc<dyn HandledRequests>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ResetPasswordHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResetPasswordHandler")
            .finish_non_exhaustive()
    }
}

/// What asking for a way back in is done with.
pub struct ResettingWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// The accounts found by their address.
    pub by_address: Arc<dyn FindsAccountByAddress>,
    /// What hashes an address, which an address with no account is counted by.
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

impl<E: EventStore<Event = Event>> std::fmt::Debug for ResettingWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResettingWith")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ResetPasswordHandler<E> {
    /// Asking for a way back in, done with `with`.
    #[must_use]
    pub fn new(with: ResettingWith<E>) -> Self {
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

    // Whether `whom` has been sent the link to register as often as it may be, at `at`.
    async fn told_to_register_enough(
        &self,
        whom: &WrittenTo,
        at: ReadOnlyDate,
    ) -> Result<bool, Failure> {
        let a_day_ago = shifted_by(at, -A_DAY);
        let lately = self
            .written
            .count_of_kind(whom, REGISTER_INSTEAD, Some(a_day_ago))
            .await?;
        let in_all = self
            .written
            .count_of_kind(whom, REGISTER_INSTEAD, None)
            .await?;
        Ok(lately >= REGISTER_INSTEAD_A_DAY || in_all >= REGISTER_INSTEAD_IN_ALL)
    }

    // Queues `kind` to `to`, about `account` where there is one, and counts it against `whom`. A link
    // is made whatever the kind, for `looked_up`, and dropped where the kind carries none, so that
    // an asking about no account does the work one about an account does.
    #[expect(
        clippy::too_many_arguments,
        reason = "each asking writes to one person about one account, and each is a different thing"
    )]
    async fn write(
        &self,
        command: &ResetPassword,
        website: Website,
        whom: &WrittenTo,
        to: &str,
        kind: &str,
        account: Option<AccountId>,
        looked_up: &AccountId,
    ) -> Result<(), Failure> {
        let at = command.stamp().requested_at();
        let carried = link_of(kind).filter(|_| account.is_some());
        let (purpose, hours) =
            carried.unwrap_or((LinkPurpose::SetNewPassword, SET_NEW_PASSWORD_LINK_HOURS));
        let until = shifted_by(at, hours * AN_HOUR);
        let link = self.links.make(website, purpose, looked_up, until, None)?;
        let mut fill = BTreeMap::new();
        if carried.is_some() {
            fill.insert("link".to_owned(), link);
        }
        self.queue
            .queue(EmailToQueue {
                kind: kind.to_owned(),
                to: to.to_owned(),
                // An email about no account is kept with the site's key rather than an account's,
                // because there is no account whose key could seal it.
                account,
                reply_to: None,
                language: command.language.clone(),
                // As the site spells its host, so that the email is written for the website its
                // link was made for.
                website: website.host().to_owned(),
                fill,
                link_works_until: carried.map(|_| until),
                queued_at: at,
            })
            .await?;
        self.written.record(whom, kind, at).await
    }
}

/// Asking for a way back in.
///
/// The shape of the work is the same whoever the address belongs to, because the answer must not
/// say: an account is looked up and loaded, counted, linked to and one email queued and counted,
/// whether the address has an account, has one that is waiting to be confirmed, or has none at all.
/// What is left to tell them apart is reading an account's events where it has some, and queuing
/// nothing for an address that has been sent the link to register as often as it may be.
///
/// A link to set a new password lasts an hour. It is shorter than the day a link to confirm an
/// address lasts because of what it does: whoever follows it chooses the password the account is
/// signed in with afterwards, and a link that sat in an inbox for days would be a key left under
/// the mat.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ResetPasswordHandler<E> {
    type Command = ResetPassword;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash`, `EmailQueue::queue` or `Links::make` does, as each says an
    /// implementation may. Where a moment it moves is moved further from the start of 1970 than a
    /// moment can be, as `shifted_by` says, which no length the application moves by comes near.
    /// Otherwise never in practice: only where `Account::email_address` does, and it says why it
    /// does not.
    async fn handle(&self, command: &ResetPassword) -> Result<(), Failure> {
        // Asked of every asking before anything else, so that a website that is not the site's is
        // refused whatever the address: refused for some addresses and not others, it would say
        // which addresses have accounts.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "Asking for a way back in came from a website that is not the site's.",
            )
        })?;
        // Claimed before anything is done, so that an asking sent twice because its answer was
        // lost sends one email rather than two. Remembered as an asking for a way back in, so that
        // an id another kind of request claimed is not taken for one: the id is whatever the
        // address the form was sent to says. The address is not in it, because nothing has asked
        // yet whether it is an address, and what is remembered is to stay short.
        let at = command.stamp().requested_at();
        let asked = format!("reset-password:{}", command.request_id());
        if !self.handled.claim(&asked, at).await? {
            return Ok(());
        }

        // Valid by now: the validation behaviour refused anything else before it got here.
        let address = EmailAddress::new(&command.email_address).map_err(as_refusal)?;
        // An address with no account has an account nobody has loaded, counted and linked to, so
        // that it does what an address with one does.
        let found = self.by_address.find(&address).await?;
        let looked_up = found.clone().unwrap_or_else(AccountId::mint);
        // Forgotten after it was found by its address: an address with no account, as it would be
        // had it been looked for a moment later.
        let account = self
            .accounts
            .load(&looked_up)
            .await?
            .filter(|account| found.is_some() && !account.forgotten());

        // Counted by the address and by the account between them, since an address is counted by
        // its keyed hash before it has an account and by the account after, and both are the one
        // inbox; and recorded against the account where there is one and the address where there
        // is not. Counting holds whoever is counted until this transaction ends.
        let by_account = WrittenTo::Account(looked_up.clone());
        let by_address = WrittenTo::EmailAddressHash(self.addresses.hash(&address));
        if inboxes_are_full(self.written.as_ref(), &[&by_account, &by_address], at).await? {
            return Ok(());
        }
        // Counted whoever the address belongs to, so that an address with an account does the same
        // work, though only one without is held to it.
        let told_enough = self.told_to_register_enough(&by_address, at).await?;

        // To the address the account holds where there is one, never the one this asking typed:
        // an address differing only in case is the same address, and not every mail host thinks
        // so.
        let Some(account) = account else {
            if told_enough {
                return Ok(());
            }
            return self
                .write(
                    command,
                    website,
                    &by_address,
                    address.as_str(),
                    REGISTER_INSTEAD,
                    None,
                    &looked_up,
                )
                .await;
        };
        // An account waiting to be confirmed has no password to replace, so what its reader needs
        // is the link they never followed.
        let kind = if account.confirmed() {
            SET_NEW_PASSWORD
        } else {
            CONFIRM_ADDRESS_AGAIN
        };
        self.write(
            command,
            website,
            &by_account,
            account.email_address().as_str(),
            kind,
            Some(looked_up.clone()),
            &looked_up,
        )
        .await
    }
}
