//! Giving somebody a role, named by their email address, since that is what the administrator
//! asking knows of them.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::profile::accounts_by_address::FindsConfirmedAccountByAddress;
use crate::operations::accounts::roles::role_operations::{administrator_asking, role_named};
use crate::ports::events::event_store::EventStore;

/// Giving whoever is at `email_address` the role `role`.
#[derive(Debug)]
pub struct AddRole {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The role, as one is kept: "administrator", "ac-world-ranking-officer" or
    /// "gc-world-ranking-officer".
    pub role: String,
    /// The email address of whoever is to be given it, as it was typed.
    pub email_address: String,
}

impl AddRole {
    /// A giving of a role, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        role: impl Into<String>,
        email_address: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            role: role.into(),
            email_address: email_address.into(),
        }
    }
}

impl Command for AddRole {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What giving somebody a role must carry, asked on the way in: an email address, taken as one is
/// wherever one is typed.
#[derive(Debug, Default)]
pub struct AddRoleValidator;

impl CommandValidator for AddRoleValidator {
    type Command = AddRole;

    fn validate(&self, command: &AddRole) -> Vec<BrokenRule> {
        match EmailAddress::new(&command.email_address) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["emailAddress".into()],
            }],
        }
    }
}

/// What giving a role is done by.
pub struct AddRoleHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn FindsConfirmedAccountByAddress>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddRoleHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddRoleHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddRoleHandler<E> {
    /// Giving roles to `accounts`, found by their address in `by_address`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        by_address: Arc<dyn FindsConfirmedAccountByAddress>,
    ) -> Self {
        Self {
            accounts,
            by_address,
        }
    }
}

fn no_such_account() -> Failure {
    Box::new(Refused::new(
        "AddRole.NoSuchAccount",
        "The address has no account that can be given a role.",
    ))
}

/// Giving somebody a role, named by their email address, as an administrator gives it.
///
/// An address with no confirmed account is refused as one with no account at all, whether nobody
/// has registered it, it is waiting to be confirmed, or its account has been forgotten. Giving a
/// role the account holds already records nothing, which the account decides. Nothing is emailed:
/// a role changes what the account can do, and nothing about how it is reached.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddRoleHandler<E> {
    type Command = AddRole;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::add_role` does, and it says why it does not.
    async fn handle(&self, command: &AddRole) -> Result<(), Failure> {
        let by = administrator_asking(&self.accounts, &command.account).await?;
        let role = role_named(&command.role, "AddRole.NoSuchRole")?;
        // Valid by now: the validation behaviour refused anything else before it got here.
        let address = EmailAddress::new(&command.email_address).map_err(as_refusal)?;
        let Some(found) = self.by_address.find_confirmed(&address).await? else {
            return Err(no_such_account());
        };
        // Loaded, since giving a role changes the account, and asked again as it is now, so that
        // one forgotten since it was found, or one the read model is out of step with, is refused
        // as one that cannot be given a role rather than by the account, whose refusal would say
        // more about somebody else's address than that.
        let mut account = self
            .accounts
            .load(&found)
            .await?
            .filter(|account| account.confirmed() && !account.forgotten())
            .ok_or_else(no_such_account)?;
        account
            .add_role(role, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;
        Ok(())
    }
}
