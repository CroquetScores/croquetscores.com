//! Changing the limits a key carries: the requests it may make a minute and a day, so that one
//! partner's can be raised without anybody else's changing with it. Only an administrator changes
//! them: a key's maker is not the one to say how much of the site's work they may use.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountState, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::api_keys::api_key_operations::FindsApiKeys;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::ports::events::event_store::EventStore;

/// Changing the limits of the key `key_id`, as the administrator `account` asks.
#[derive(Debug)]
pub struct ChangeApiKeyLimits {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The key, as its id is written, which the account's list carries.
    pub key_id: String,
    /// The requests it may make a minute.
    pub per_minute: f64,
    /// The requests it may make a day.
    pub per_day: f64,
}

impl ChangeApiKeyLimits {
    /// A change of limits, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        key_id: impl Into<String>,
        per_minute: f64,
        per_day: f64,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            key_id: key_id.into(),
            per_minute,
            per_day,
        }
    }
}

impl Command for ChangeApiKeyLimits {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a change of limits must carry, asked on the way in: a key's id, and limits breaking none of
/// their own rules, the id first, since limits for no key are nothing to judge.
#[derive(Debug, Default)]
pub struct ChangeApiKeyLimitsValidator;

impl CommandValidator for ChangeApiKeyLimitsValidator {
    type Command = ChangeApiKeyLimits;

    fn validate(&self, command: &ChangeApiKeyLimits) -> Vec<BrokenRule> {
        if let Err(failure) = ApiKeyId::from_str(&command.key_id) {
            return vec![BrokenRule {
                code: failure.code(),
                fields: vec!["keyId".into()],
            }];
        }
        match ApiKeyLimits::new(command.per_minute, command.per_day) {
            Ok(_) => Vec::new(),
            Err(failure) => vec![BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["limits".into()],
            }],
        }
    }
}

/// What changing a key's limits is done by.
pub struct ChangeApiKeyLimitsHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    keys: Arc<dyn FindsApiKeys>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeApiKeyLimitsHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeApiKeyLimitsHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeApiKeyLimitsHandler<E> {
    /// Changing the limits of keys found in `keys`, of `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        keys: Arc<dyn FindsApiKeys>,
    ) -> Self {
        Self { accounts, keys }
    }
}

fn no_such_api_key() -> Failure {
    Box::new(Refused::new(
        "ChangeApiKeyLimits.NoSuchApiKey",
        "There is no such key.",
    ))
}

/// Changing the limits of one key, as an administrator asks. The key is found wherever it is kept,
/// by its id, since the administrator asking is not the account it belongs to; a key that does not
/// work, never made or revoked or of a forgotten account, is no such key. Limits the key has already
/// record nothing, which the account decides.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeApiKeyLimitsHandler<E> {
    type Command = ChangeApiKeyLimits;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::change_api_key_limits` does, and it says why it does not.
    async fn handle(&self, command: &ChangeApiKeyLimits) -> Result<(), Failure> {
        // Asked first, so that nobody else learns by asking which keys there are.
        let by = administrator_asking(&self.accounts, &command.account).await?;
        // Made from what the validator has already found sound, so neither refuses here.
        let id = ApiKeyId::from_str(&command.key_id).map_err(as_refusal)?;
        let limits = ApiKeyLimits::new(command.per_minute, command.per_day).map_err(as_refusal)?;
        let Some(found) = self.keys.account_of(id.value()).await? else {
            return Err(no_such_api_key());
        };
        // Asked again of the account as it is now, since a key revoked, or an account forgotten,
        // after the read model was asked would otherwise be changed, or refused by the account in
        // words of its own.
        let mut account = self
            .accounts
            .load(&found)
            .await?
            .filter(|account| {
                !account.forgotten()
                    && account
                        .api_keys()
                        .iter()
                        .any(|key| key.id == id.value() && !key.revoked)
            })
            .ok_or_else(no_such_api_key)?;
        account
            .change_api_key_limits(&id, &limits, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.accounts.save(&mut account).await?;
        Ok(())
    }
}
