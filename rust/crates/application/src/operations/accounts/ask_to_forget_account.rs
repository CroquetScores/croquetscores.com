//! Asking to forget the account the reader is signed in to: the first of the two askings forgetting
//! takes, since it cannot be undone. It sends a link to the account's own address, so that whoever
//! asks has to be able to read the account's email as well as be signed in to it, and forgets
//! nothing.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::aggregate_repository::AggregateRepository;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::email_queue::{EmailQueue, EmailToQueue};
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::links::{LinkPurpose, Links};
use crate::moments::shifted_by;
use crate::operations::accounts::forgetting_links::FORGETTING_LINK_WORKS_FOR_MINUTES;

const CONFIRM_FORGETTING: &str = "Email.ConfirmForgetting";

/// Asking to forget `account`.
#[derive(Debug)]
pub struct AskToForgetAccount {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The language to write to the account's address in: one the site speaks, chosen by the web
    /// layer from what the reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl AskToForgetAccount {
    /// An asking, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing`, as every command is.
    pub fn new(
        account: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: Option<ReadOnlyDate>,
    ) -> Result<Self, Refused> {
        Ok(Self {
            stamp: Stamp::new(requested_at, None)?,
            account: account.into(),
            language: language.into(),
            website: website.into(),
        })
    }
}

impl Command for AskToForgetAccount {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What asking to forget an account is done by.
pub struct AskToForgetAccountHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    queue: Arc<dyn EmailQueue>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> AskToForgetAccountHandler<E> {
    /// Asking to forget `accounts`, writing to them through `queue` with links `links` makes.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        queue: Arc<dyn EmailQueue>,
        links: Arc<dyn Links>,
    ) -> Self {
        Self {
            accounts,
            queue,
            links,
        }
    }
}

/// Sending the link to confirm forgetting to the account's own address. An account the store has
/// never heard of, or one forgotten already, has nothing to forget, and nothing is sent.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AskToForgetAccountHandler<E> {
    type Command = AskToForgetAccount;

    async fn handle(&self, command: &AskToForgetAccount) -> Result<(), Failure> {
        // Asked before the account, so that a website that is not the site's is refused whatever
        // the account, as asking to set a password refuses one, rather than for some accounts and
        // not others.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "Forgetting was asked from a website that is not the site's.",
            )
        })?;
        let id = AccountId::read(&command.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let Some(account) = self
            .accounts
            .load(&id)
            .await?
            .filter(|account| !account.forgotten())
        else {
            return Ok(());
        };
        let at = command.stamp().requested_at();
        let until = shifted_by(at, FORGETTING_LINK_WORKS_FOR_MINUTES * 60 * 1000);
        let link = self
            .links
            .make(website, LinkPurpose::ConfirmForgetting, &id, until, None)?;
        self.queue
            .queue(EmailToQueue {
                kind: CONFIRM_FORGETTING.to_owned(),
                to: account.email_address().as_str().to_owned(),
                account: Some(id),
                reply_to: None,
                language: command.language.clone(),
                website: website.host().to_owned(),
                fill: BTreeMap::from([("link".to_owned(), link)]),
                link_works_until: Some(until),
                queued_at: at,
            })
            .await
    }
}
