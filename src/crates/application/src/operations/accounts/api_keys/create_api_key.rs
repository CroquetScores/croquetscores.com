//! Making a key an app can use in place of a password, for the account the reader is signed in to:
//! a label to tell it apart by, what it may do, and the tournament it is limited to, if any.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can make a key for another account.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::ports::accounts::api_keys::ApiKeys;
use crate::ports::events::event_store::EventStore;

/// Making a key for `account`.
#[derive(Debug)]
pub struct CreateApiKey {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// What its maker calls it, as it was typed.
    pub label: String,
    /// What it may do, as a scope is written: "read" or "read-and-write".
    pub scope: String,
    /// The tournament it is limited to, as its id is written, or nothing where it is limited to
    /// none.
    pub tournament: Option<String>,
}

impl CreateApiKey {
    /// A making of a key, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        label: impl Into<String>,
        scope: impl Into<String>,
        tournament: Option<&str>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            label: label.into(),
            scope: scope.into(),
            tournament: tournament.map(str::to_owned),
        }
    }
}

/// A key just made: its id, and the key itself, which is shown here and nowhere after. Its `Debug`
/// leaves the key out, since it is a way in, and must not be written anywhere an answer is.
pub struct CreatedApiKey {
    /// The key's id, which revoking it and changing its limits name it by.
    pub id: String,
    /// The key.
    pub key: String,
}

impl std::fmt::Debug for CreatedApiKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreatedApiKey")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl Command for CreateApiKey {
    type Answer = CreatedApiKey;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What making a key must carry, asked on the way in: a label, a scope and, where there is one, a
/// tournament's id, each breaking none of its own rules.
#[derive(Debug, Default)]
pub struct CreateApiKeyValidator;

impl CommandValidator for CreateApiKeyValidator {
    type Command = CreateApiKey;

    fn validate(&self, command: &CreateApiKey) -> Vec<BrokenRule> {
        let mut broken = Vec::new();
        if let Err(failure) = ApiKeyLabel::new(&command.label) {
            broken.push(BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["label".into()],
            });
        }
        if let Err(failure) = ApiKeyScope::from_str(&command.scope) {
            broken.push(BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["scope".into()],
            });
        }
        if let Some(Err(failure)) = command.tournament.as_deref().map(TournamentId::from_str) {
            broken.push(BrokenRule {
                code: failure.code(),
                fields: vec!["tournament".into()],
            });
        }
        broken
    }
}

/// What making a key is done by.
pub struct CreateApiKeyHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    keys: Arc<dyn ApiKeys>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for CreateApiKeyHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateApiKeyHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> CreateApiKeyHandler<E> {
    /// Making keys, with `keys`, for `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        keys: Arc<dyn ApiKeys>,
    ) -> Self {
        Self { accounts, keys }
    }
}

/// Making a key for the account the reader is signed in to, with the usual limits. Only the hash of
/// the key is kept; the key itself is answered once. An account not in use, not yet confirmed or
/// forgotten, is refused by the account.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for CreateApiKeyHandler<E> {
    type Command = CreateApiKey;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `ApiKeys::make` or `EventStore::append_events` does, as each says an implementation
    /// may. Otherwise never in practice: only where `Account::create_api_key` does, and it says why
    /// it does not.
    async fn handle(&self, command: &CreateApiKey) -> Result<CreatedApiKey, Failure> {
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
        // Made from what the validator has already found sound, so none of these refuses here.
        let label = ApiKeyLabel::new(&command.label).map_err(as_refusal)?;
        let scope = ApiKeyScope::from_str(&command.scope).map_err(as_refusal)?;
        let tournament = command
            .tournament
            .as_deref()
            .map(TournamentId::from_str)
            .transpose()
            .map_err(as_refusal)?;
        let key_id = ApiKeyId::mint();
        let made = self.keys.make();
        account
            .create_api_key(
                &key_id,
                &made.hash,
                &label,
                scope,
                tournament.as_ref().map(TournamentId::value),
                &ApiKeyLimits::usual(),
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;
        Ok(CreatedApiKey {
            id: key_id.value().to_owned(),
            key: made.key,
        })
    }
}
