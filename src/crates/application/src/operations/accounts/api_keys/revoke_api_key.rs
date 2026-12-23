//! Revoking one of the keys of the account the reader is signed in to, so that an app that is lost,
//! or no longer wanted, can do nothing more.
//!
//! It names the account the reader is signed in to, never one they chose: a key of another account
//! is not found, as if there were none, so that nobody can tell by asking which keys exist.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState, ApiKeyId};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::ports::events::event_store::EventStore;

/// Revoking the key `key_id` of `account`.
#[derive(Debug)]
pub struct RevokeApiKey {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The key, as its id is written.
    pub key_id: String,
}

impl RevokeApiKey {
    /// A revoking, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        key_id: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            key_id: key_id.into(),
        }
    }
}

impl Command for RevokeApiKey {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a revoking must carry, asked on the way in: a key's id.
#[derive(Debug, Default)]
pub struct RevokeApiKeyValidator;

impl CommandValidator for RevokeApiKeyValidator {
    type Command = RevokeApiKey;

    fn validate(&self, command: &RevokeApiKey) -> Vec<BrokenRule> {
        match ApiKeyId::from_str(&command.key_id) {
            Ok(_) => Vec::new(),
            Err(failure) => vec![BrokenRule {
                code: failure.code(),
                fields: vec!["keyId".into()],
            }],
        }
    }
}

/// What revoking a key is done by.
pub struct RevokeApiKeyHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RevokeApiKeyHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RevokeApiKeyHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RevokeApiKeyHandler<E> {
    /// Revoking the keys of `accounts`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>) -> Self {
        Self { accounts }
    }
}

/// Revoking a key of the account the reader is signed in to, for good: a key revoked stays in the
/// account's list, marked revoked, and never works again. The account decides the rest: a key it
/// never made is refused as no key of its own, whoever's it is; one revoked already records
/// nothing and is not refused, so that a request sent twice does no harm; and a forgotten account
/// has no keys to revoke. It answers with the account, so that whoever asked can say whose keys to
/// show.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RevokeApiKeyHandler<E> {
    type Command = RevokeApiKey;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::revoke_api_key` does, and it says why it does not.
    async fn handle(&self, command: &RevokeApiKey) -> Result<AccountId, Failure> {
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        // The session names it, but a session can outlive what it names.
        let mut account = self.accounts.load(&id).await?.ok_or_else(|| -> Failure {
            Box::new(Refused::new(
                "Account.NotFound",
                "There is no such account.",
            ))
        })?;
        // Made from what the validator has already found sound, so it does not refuse here.
        let key = ApiKeyId::from_str(&command.key_id).map_err(as_refusal)?;
        account
            .revoke_api_key(&key, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;
        Ok(id)
    }
}
