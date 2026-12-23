//! Knowing who a key an app sends belongs to, and what it may do: the whole of how a key is told from
//! any other string. It is hashed and the hash is looked up, so nothing is compared that could be read
//! back as a key.

use std::sync::Arc;

use async_trait::async_trait;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::api_keys::api_key_operations::FindsApiKeys;
use crate::ports::accounts::api_keys::ApiKeys;

/// Who `key` belongs to. Its `Debug` leaves the key out, since it is a way in.
pub struct IdentifyApiKey {
    /// The key, as the app sent it.
    pub key: String,
}

impl std::fmt::Debug for IdentifyApiKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IdentifyApiKey")
            .finish_non_exhaustive()
    }
}

/// Who a key belongs to and what it may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyIdentified {
    /// The account it acts for, as its id is written.
    pub account: String,
    /// Its id.
    pub key_id: String,
    /// Whether it may read, which every key may.
    pub may_read: bool,
    /// Whether it may write.
    pub may_write: bool,
    /// The tournament it is limited to, where it is limited to one.
    pub tournament: Option<String>,
    /// How many requests it may make a minute.
    pub per_minute: i64,
    /// How many requests it may make a day.
    pub per_day: i64,
}

impl Query for IdentifyApiKey {
    type Answer = Option<ApiKeyIdentified>;
}

/// What knowing who a key belongs to is done by.
pub struct IdentifyApiKeyHandler {
    found: Arc<dyn FindsApiKeys>,
    keys: Arc<dyn ApiKeys>,
}

impl std::fmt::Debug for IdentifyApiKeyHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IdentifyApiKeyHandler")
            .finish_non_exhaustive()
    }
}

impl IdentifyApiKeyHandler {
    /// Knowing keys found in `found`, by the hash `keys` makes of them.
    #[must_use]
    pub fn new(found: Arc<dyn FindsApiKeys>, keys: Arc<dyn ApiKeys>) -> Self {
        Self { found, keys }
    }
}

/// Who a key belongs to, asked of where the keys that work are found and never of the events: an
/// account's events include every time its owner signed in. A key not known, one revoked, and one
/// whose account is forgotten are all answered with nothing, and look the same to whoever asks, since
/// which of them it was is what must not be said. A key acts as its account, limited by its own scope
/// and tournament, whatever roles the account holds.
#[async_trait]
impl QueryHandler for IdentifyApiKeyHandler {
    type Query = IdentifyApiKey;

    async fn handle(&self, query: &IdentifyApiKey) -> Result<Option<ApiKeyIdentified>, Failure> {
        let found = self.found.find_by_hash(&self.keys.hash(&query.key)).await?;
        Ok(found.map(|key| ApiKeyIdentified {
            account: key.account.value().to_owned(),
            key_id: key.key_id,
            may_read: true,
            may_write: key.may_write,
            tournament: key.tournament,
            per_minute: key.per_minute,
            per_day: key.per_day,
        }))
    }
}
