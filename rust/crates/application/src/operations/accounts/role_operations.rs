//! What giving a role, taking one, and listing who holds one share: that only an administrator may
//! ask, and finding the role a request names.

use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;

/// The refusal of whoever asks without holding the Administrator role.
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
    let id = AccountId::read(written).map_err(|failure| {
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
    Role::read(written).ok_or_else(|| -> Failure {
        Box::new(Refused::new(no_such_role, "There is no such role."))
    })
}
