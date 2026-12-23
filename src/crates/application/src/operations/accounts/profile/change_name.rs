//! Changing what an account is called: the account the reader is signed in to, and the name they
//! typed.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can rename another account.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;

/// Calling `account` `name`.
#[derive(Debug)]
pub struct ChangeName {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The name, as it was typed.
    pub name: String,
}

impl ChangeName {
    /// A change of name, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        name: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            name: name.into(),
        }
    }
}

impl Command for ChangeName {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a change of name must carry, asked on the way in: a name the rules confirming asks allow,
/// since it is the same name.
#[derive(Debug, Default)]
pub struct ChangeNameValidator;

impl CommandValidator for ChangeNameValidator {
    type Command = ChangeName;

    fn validate(&self, command: &ChangeName) -> Vec<BrokenRule> {
        match PersonName::new(&command.name) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["name".into()],
            }],
        }
    }
}

/// What changing a name is done by.
pub struct ChangeNameHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeNameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeNameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeNameHandler<E> {
    /// Changing names in `accounts`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>) -> Self {
        Self { accounts }
    }
}

/// Changing what the account the reader is signed in to is called.
///
/// Nothing is emailed: what an account is called says nothing about who can reach it. Whether the
/// account can be renamed at all, confirmed and not forgotten, is the account's to say, and it says
/// so by refusing. The name it has already records nothing.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeNameHandler<E> {
    type Command = ChangeName;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::change_name` does, and it says why it does not.
    async fn handle(&self, command: &ChangeName) -> Result<AccountId, Failure> {
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        // The session names it, but a session can outlive what it names, a database restored from
        // before the account was made, say: refused, so that whoever asked is told rather than
        // shown the site failing.
        let Some(mut account) = self.accounts.load(&id).await? else {
            return Err(Box::new(Refused::new(
                "Account.NotFound",
                "There is no account of that id.",
            )));
        };
        // Found sound by the validator in front of this, and refused here by the name's own rule
        // where nothing stood in front of it to ask.
        let name = PersonName::new(&command.name)
            .map_err(|broken| Refused::new(broken.code().as_str(), "The name breaks its rules."))?;
        account
            .change_name(&name, command.stamp().requested_at())
            .map_err(|failure| Refused::new(failure.code(), "The account cannot be renamed."))?;
        self.accounts.save(&mut account).await?;
        Ok(id)
    }
}
