//! The keys that work, of every account, as an administrator lists them to change one partner's
//! limits: each with the name of its account, what it is called, what it may do and the limits it
//! carries, and never the key itself, which the site does not keep.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountState};
use croquetscores_domain::events::Event;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::api_keys::api_key_operations::FindsApiKeys;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::ports::events::event_store::EventStore;

/// The keys of every account, as the account `account` lists them.
#[derive(Debug)]
pub struct ApiKeysOfEveryAccount {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
}

/// A key of an account, as an administrator sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiKeyOfAnAccount {
    /// Its id, which changing its limits names it by.
    pub id: String,
    /// What its account is called.
    pub owner: String,
    /// What its maker called it.
    pub label: String,
    /// Whether it may read.
    pub may_read: bool,
    /// Whether it may write.
    pub may_write: bool,
    /// How many requests it may make a minute.
    pub per_minute: f64,
    /// How many requests it may make a day.
    pub per_day: f64,
    /// When it was made, as a moment is written.
    pub made_at: String,
}

impl Query for ApiKeysOfEveryAccount {
    type Answer = Vec<ApiKeyOfAnAccount>;
}

/// What listing every account's keys is done by.
pub struct ApiKeysOfEveryAccountHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    keys: Arc<dyn FindsApiKeys>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ApiKeysOfEveryAccountHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApiKeysOfEveryAccountHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ApiKeysOfEveryAccountHandler<E> {
    /// Listing the keys found in `keys`, of `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        keys: Arc<dyn FindsApiKeys>,
    ) -> Self {
        Self { accounts, keys }
    }
}

/// The keys that work, of every account, in the order they were made, those made at one moment by
/// their ids, so that the list is in the same order however often it is asked. Only an administrator
/// can ask, so that nobody else learns by asking which keys there are or whose.
///
/// The keys are found in the read model and read of their accounts, each account loaded once, which
/// is a handful of accounts with keys. A key revoked works for nobody and is not listed, and
/// neither are the keys of an account forgotten: the read model deletes their rows, and the account
/// is asked again besides, since the read model is kept as events are projected and is only as
/// current as whatever asks it makes it.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ApiKeysOfEveryAccountHandler<E> {
    type Query = ApiKeysOfEveryAccount;

    async fn handle(
        &self,
        query: &ApiKeysOfEveryAccount,
    ) -> Result<Vec<ApiKeyOfAnAccount>, Failure> {
        administrator_asking(&self.accounts, &query.account).await?;
        let mut loaded: HashMap<String, Option<Account>> = HashMap::new();
        let mut found = Vec::new();
        for (id, key_id) in self.keys.all().await? {
            if !loaded.contains_key(id.value()) {
                let account = self.accounts.load(&id).await?;
                loaded.insert(id.value().to_owned(), account);
            }
            let Some(Some(account)) = loaded.get(id.value()) else {
                continue;
            };
            if account.forgotten() {
                continue;
            }
            let Some(key) = account
                .api_keys()
                .iter()
                .find(|key| key.id == key_id && !key.revoked)
            else {
                continue;
            };
            found.push(ApiKeyOfAnAccount {
                id: key.id.clone(),
                owner: account
                    .name()
                    .map_or_else(Default::default, |name| name.as_str().to_owned()),
                label: key.label.clone(),
                may_read: key.scope.may_read(),
                may_write: key.scope.may_write(),
                per_minute: key.limits.per_minute(),
                per_day: key.limits.per_day(),
                made_at: key.made_at.to_iso_string(),
            });
        }
        found.sort_by(|one, other| {
            one.made_at
                .cmp(&other.made_at)
                .then_with(|| one.id.cmp(&other.id))
        });
        Ok(found)
    }
}
