//! What giving a role, taking one, and listing who holds one share: that only an administrator may
//! ask, finding the role a request names, and where the accounts holding each role are found.

use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;

/// Where the accounts holding each role are found.
#[async_trait]
pub trait AccountsByRole: Send + Sync + 'static {
    /// Every account holding `role`, in no order.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn holding(&self, role: Role) -> Result<Vec<AccountId>, Failure>;

    /// Every account holding `role`, in no order, each held until the request is kept: whoever
    /// else takes hold of them waits until then, and finds them as this request left them.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn hold_every(&self, role: Role) -> Result<Vec<AccountId>, Failure>;
}

/// The refusal of whoever asks without holding the Administrator role, kept in one place since it
/// is said both before the administrators are held and, where taking the role is asked, again once
/// they are.
#[must_use]
pub fn not_an_administrator() -> Failure {
    Box::new(Refused::new(
        "Account.NotAnAdministrator",
        "Only an administrator can ask for this.",
    ))
}

/// The account `written`, which asks, once it is known to hold the Administrator role. Anybody else
/// is refused with `Account.NotAnAdministrator`: an account there is not, as one whose session
/// outlived it, and a forgotten one, which holds no role, alike. One written as no account's id is
/// a mistake in whatever asked, and is refused as one.
///
/// # Errors
///
/// Those refusals, and the store's own failure.
pub async fn administrator_asking<E: EventStore<Event = Event>>(
    accounts: &AggregateRepository<AccountState, E>,
    written: &str,
) -> Result<AccountId, Failure> {
    let id = AccountId::from_str(written).map_err(|failure| {
        Refused::new(failure.code(), "The account asking is not an account's id.")
    })?;
    let asking = accounts.load(&id).await?;
    if !asking.is_some_and(|account| account.is_administrator()) {
        return Err(not_an_administrator());
    }
    Ok(id)
}

/// The role `written` names, as a role is kept, or refused as `no_such_role`. Asked after whoever
/// asks is known to be an administrator, so that nobody else learns which roles there are.
///
/// # Errors
///
/// `no_such_role`, where it names none.
pub fn role_named(written: &str, no_such_role: &'static str) -> Result<Role, Failure> {
    Role::from_str(written)
        .map_err(|_| -> Failure { Box::new(Refused::new(no_such_role, "There is no such role.")) })
}
