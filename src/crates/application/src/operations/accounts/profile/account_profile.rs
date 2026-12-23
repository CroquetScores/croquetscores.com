//! What the account the reader is signed in to is called, and where it is reached: nothing, where
//! there is nothing to show.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can read another account's name or address. It changes nothing.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::ports::events::event_store::EventStore;

/// The profile of `account`.
#[derive(Debug)]
pub struct AccountProfile {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
}

/// What an account is called, the email address it is reached at, whether it has a password (one
/// made by signing in with Google has none, and nothing that asks for the password it has now is
/// offered to it), and whether it holds the Administrator role, without which the administrator's
/// pages are not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// What it is called.
    pub name: String,
    /// Where it is reached.
    pub email_address: String,
    /// Whether it has a password.
    pub has_password: bool,
    /// Whether it holds the Administrator role.
    pub is_administrator: bool,
}

impl Query for AccountProfile {
    type Answer = Option<Profile>;
}

/// What finding a profile is done by.
pub struct AccountProfileHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AccountProfileHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountProfileHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AccountProfileHandler<E> {
    /// Finding profiles among `accounts`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>) -> Self {
        Self { accounts }
    }
}

/// An account's profile, as the account has it now. A forgotten account has nothing left to show,
/// and one never confirmed has no name yet and cannot be signed in to, so each is answered with
/// nothing, as an account the store has never heard of is. The pages treat an answer of nothing as
/// nobody signed in.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for AccountProfileHandler<E> {
    type Query = AccountProfile;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Account::email_address` does, and it says why it does not.
    async fn handle(&self, query: &AccountProfile) -> Result<Option<Profile>, Failure> {
        let id = AccountId::from_str(&query.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let Some(account) = self.accounts.load(&id).await? else {
            return Ok(None);
        };
        // Asked whether it is confirmed and not only whether it has a name: a name is read back from
        // whatever its stream holds, and nobody has shown an account never confirmed is theirs.
        if account.forgotten() || !account.confirmed() {
            return Ok(None);
        }
        Ok(account.name().map(|name| Profile {
            name: name.as_str().to_owned(),
            email_address: account.email_address().as_str().to_owned(),
            has_password: account.password_hash().is_some(),
            is_administrator: account.is_administrator(),
        }))
    }
}
