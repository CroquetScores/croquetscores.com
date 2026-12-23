//! The keys of the account the reader is signed in to, as its owner sees them: never the keys
//! themselves, which the site does not keep.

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

/// The keys of `account`.
#[derive(Debug)]
pub struct ApiKeysOfAccount {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
}

/// A key of an account, as its owner sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiKeyShown {
    /// Its id.
    pub id: String,
    /// What its maker called it.
    pub label: String,
    /// Whether it may read.
    pub may_read: bool,
    /// Whether it may write.
    pub may_write: bool,
    /// The tournament it is limited to, where it is limited to one.
    pub tournament: Option<String>,
    /// How many requests it may make a minute.
    pub per_minute: f64,
    /// How many requests it may make a day.
    pub per_day: f64,
    /// When it was made, as a moment is written.
    pub made_at: String,
    /// Whether it has been revoked.
    pub revoked: bool,
}

impl Query for ApiKeysOfAccount {
    type Answer = Vec<ApiKeyShown>;
}

/// What listing an account's keys is done by.
pub struct ApiKeysOfAccountHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ApiKeysOfAccountHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApiKeysOfAccountHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ApiKeysOfAccountHandler<E> {
    /// Listing the keys of `accounts`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>) -> Self {
        Self { accounts }
    }
}

/// The keys of an account, in the order they were made. An account the store has never heard of
/// has none, and a forgotten one has had every key taken away.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ApiKeysOfAccountHandler<E> {
    type Query = ApiKeysOfAccount;

    async fn handle(&self, query: &ApiKeysOfAccount) -> Result<Vec<ApiKeyShown>, Failure> {
        let id = AccountId::from_str(&query.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let Some(account) = self.accounts.load(&id).await? else {
            return Ok(Vec::new());
        };
        Ok(account
            .api_keys()
            .iter()
            .map(|key| ApiKeyShown {
                id: key.id.clone(),
                label: key.label.clone(),
                may_read: key.scope.may_read(),
                may_write: key.scope.may_write(),
                tournament: key.tournament.clone(),
                per_minute: key.limits.per_minute(),
                per_day: key.limits.per_day(),
                made_at: key.made_at.to_iso_string(),
                revoked: key.revoked,
            })
            .collect())
    }
}
