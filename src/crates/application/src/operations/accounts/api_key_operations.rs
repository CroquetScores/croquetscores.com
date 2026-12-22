//! What making, revoking, listing, identifying and changing the limits of a key share: where a key
//! is found by its hash and by its id.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;

use crate::mediator::failure::Failure;

/// A key that works, as it is found by its hash: whose it is, what it may do, and what it may ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyFound {
    /// The account it acts for.
    pub account: AccountId,
    /// Its id.
    pub key_id: String,
    /// Whether it may write; every key may read.
    pub may_write: bool,
    /// The tournament it is limited to, where it is limited to one.
    pub tournament: Option<String>,
    /// How many requests it may make a minute.
    pub per_minute: i64,
    /// How many requests it may make a day.
    pub per_day: i64,
}

/// Where the keys that work are found.
#[async_trait]
pub trait FindsApiKeys: Send + Sync + 'static {
    /// The key whose hash is `hash`, where it is one that works: made, not revoked, and of an
    /// account not forgotten.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn find_by_hash(&self, hash: &str) -> Result<Option<ApiKeyFound>, Failure>;

    /// The account the key `key_id` belongs to, where it is one that works: what the keys of
    /// accounts other than the one asking are found by, since an administrator changing a key's
    /// limits names the key and not its account.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn account_of(&self, key_id: &str) -> Result<Option<AccountId>, Failure>;

    /// Every key that works, as its account and its id, in no order: what an administrator
    /// listing the keys of every account starts from.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn all(&self) -> Result<Vec<(AccountId, String)>, Failure>;
}
