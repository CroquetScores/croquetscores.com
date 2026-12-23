//! The accounts holding a role, by name in alphabetical order, as the account the reader is signed
//! in to lists them.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::text::by_name;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::roles::role_operations::{
    AccountsByRole, administrator_asking, role_named,
};
use crate::ports::events::event_store::EventStore;

/// The accounts holding `role`, as the account `account` lists them.
#[derive(Debug)]
pub struct AccountsWithRole {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The role, as one is kept: "administrator", "ac-world-ranking-officer" or
    /// "gc-world-ranking-officer".
    pub role: String,
}

/// An account holding a role, as an administrator lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountWithRole {
    /// The account's id, which is what taking the role names it by.
    pub id: String,
    /// The account's name, which is what a reader knows somebody by.
    pub name: String,
}

impl Query for AccountsWithRole {
    type Answer = Vec<AccountWithRole>;
}

/// What listing the accounts holding a role is done by.
pub struct AccountsWithRoleHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_role: Arc<dyn AccountsByRole>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AccountsWithRoleHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountsWithRoleHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AccountsWithRoleHandler<E> {
    /// Listing `accounts`, found by their roles in `by_role`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        by_role: Arc<dyn AccountsByRole>,
    ) -> Self {
        Self { accounts, by_role }
    }
}

/// The accounts holding a role, found in the read model and named from their own streams. The read
/// model keeps no name, since a name is personal and is kept sealed in the account's events; and
/// the accounts holding a role are a handful, so reading each is cheap.
///
/// Only an administrator can ask, and a role there is not is refused, after who asks is known to be
/// one. The administrator asking is left out of the administrators, since the list is for taking
/// the role away and they cannot take that one from themselves. An account with no name to read is
/// left out.
///
/// In alphabetical order, as a list of people is looked down for a name: the names compared as a
/// reader would, and, so that an accented name comes among the plain ones beginning with its
/// letter; and two accounts with the same name by their ids, so that the order is the same
/// however often it is asked.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for AccountsWithRoleHandler<E> {
    type Query = AccountsWithRole;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `by_name` does, and it says why it does not.
    async fn handle(&self, query: &AccountsWithRole) -> Result<Vec<AccountWithRole>, Failure> {
        let by = administrator_asking(&self.accounts, &query.account).await?;
        let role = role_named(&query.role, "AccountsWithRole.NoSuchRole")?;
        let mut answered = Vec::new();
        for id in self.by_role.holding(role).await? {
            if role == Role::Administrator && id == by {
                continue;
            }
            // Not asked whether it is forgotten: the read model is told of forgetting in the request
            // that keeps it, and a query reads one moment, so an account found holding a role is
            // not.
            let Some(account) = self.accounts.load(&id).await? else {
                continue;
            };
            if let Some(name) = account.name() {
                answered.push(AccountWithRole {
                    id: id.value().to_owned(),
                    name: name.as_str().to_owned(),
                });
            }
        }
        answered.sort_by(|one, other| {
            by_name(&one.name, &other.name).then_with(|| one.id.cmp(&other.id))
        });
        Ok(answered)
    }
}
