//! Taking a role from somebody, named by their account's id, since they are chosen from those
//! holding it rather than typed.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::roles::role_operations::{
    AccountsByRole, administrator_asking, not_an_administrator, role_named,
};
use crate::ports::events::event_store::EventStore;

/// Taking the role `role` from `holder`.
#[derive(Debug)]
pub struct RemoveRole {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The role, as one is kept: "administrator", "ac-world-ranking-officer" or
    /// "gc-world-ranking-officer".
    pub role: String,
    /// Whoever is to lose it, by their account's id, as it is written.
    pub holder: String,
}

impl RemoveRole {
    /// A taking of a role, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        role: impl Into<String>,
        holder: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            role: role.into(),
            holder: holder.into(),
        }
    }
}

impl Command for RemoveRole {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What taking a role is done by.
pub struct RemoveRoleHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_role: Arc<dyn AccountsByRole>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RemoveRoleHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveRoleHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RemoveRoleHandler<E> {
    /// Taking roles from `accounts`, the administrators among them found in `by_role`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        by_role: Arc<dyn AccountsByRole>,
    ) -> Self {
        Self { accounts, by_role }
    }
}

fn no_such_account() -> Failure {
    Box::new(Refused::new(
        "RemoveRole.NoSuchAccount",
        "There is no such account.",
    ))
}

/// Taking a role from somebody, named by their account's id, as an administrator takes it.
///
/// An administrator cannot take the Administrator role from themselves: it is refused here as well
/// as not offered, because the last administrator taking it from themselves would leave the site
/// with none, which only the database could then undo. Taking a role an account does not hold
/// records nothing, which the account decides.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RemoveRoleHandler<E> {
    type Command = RemoveRole;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::remove_role` does, and it says why it does not.
    async fn handle(&self, command: &RemoveRole) -> Result<(), Failure> {
        let by = administrator_asking(&self.accounts, &command.account).await?;
        let role = role_named(&command.role, "RemoveRole.NoSuchRole")?;
        // Chosen from those holding the role, so one that is no account's id is no account there
        // is.
        let holder = AccountId::from_str(&command.holder).map_err(|_| no_such_account())?;
        if role == Role::Administrator && holder == by {
            return Err(Box::new(Refused::new(
                "RemoveRole.Yourself",
                "An administrator cannot take the Administrator role from themselves.",
            )));
        }
        // The last two administrators taking the role from each other at once would each be found
        // an administrator before the other had taken it, and leave the site with none. So the
        // administrators are held first, and whoever asks is asked again whether they are one: the
        // second to ask waits, and then finds the role already taken from them.
        if role == Role::Administrator
            && !self
                .by_role
                .hold_every(Role::Administrator)
                .await?
                .contains(&by)
        {
            return Err(not_an_administrator());
        }
        // A forgotten account holds no role, and refuses whatever is asked of it, so it is refused
        // as one there is not.
        let mut account = self
            .accounts
            .load(&holder)
            .await?
            .filter(|account| !account.forgotten())
            .ok_or_else(no_such_account)?;
        account
            .remove_role(role, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;
        Ok(())
    }
}
