//! The steps of the accounts by the keys that work: keys made, revoked and changed on the world's
//! accounts, through the store, looked for in the read model, projected into again and rebuilt. A
//! key is named by what a scenario calls it, and its hash made of that name, as the site makes the
//! hash of a key. Included by the steps of the read model's feature.
use std::sync::Arc;

use croquetscores_application::operations::accounts::api_keys::api_key_operations::{
    ApiKeyFound, FindsApiKeys as _,
};
use croquetscores_application::ports::accounts::api_keys::ApiKeys;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::{AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use cucumber::{given, then, when};

use crate::keeping_accounts::{KeepingAccounts, Lookup, code_of, moment};

impl KeepingAccounts {
    /// The read model of the accounts by their API keys.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `KeepingAccounts::postgres` says.
    fn by_api_key(&self) -> Arc<AccountsByApiKey> {
        Arc::clone(&self.postgres().by_api_key)
    }

    /// The id of the key the scenario calls `name`.
    ///
    /// # Panics
    ///
    /// Where no key called `name` was made.
    fn key_id(&self, name: &str) -> ApiKeyId {
        self.keys_made
            .ids
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("No key {name} was made."))
    }

    /// The key that was found.
    ///
    /// # Panics
    ///
    /// Where nothing has been looked for yet, or no key was found.
    fn found_key(&self) -> &ApiKeyFound {
        self.keys_made
            .found
            .expect_found("Nothing was looked for.", "No key was found.")
    }

    /// Every row of the table of keys, as text, in the order of their hashes.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or the database cannot be reached or does not take the
    /// query, as `KeepingAccounts::rows` says.
    async fn key_rows(&self) -> Vec<String> {
        self.rows("select r::text from accounts_by_api_key r order by key_hash")
            .await
    }
}

/// Stands up what keeps the accounts, with the read model of their API keys.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says.
#[given(expr = "the accounts by API key read model")]
async fn the_read_model(world: &mut KeepingAccounts) {
    world.ensure().await;
}

#[given(expr = "the next key may read and write")]
fn may_read_and_write(world: &mut KeepingAccounts) {
    world.keys_made.scope = Some(ApiKeyScope::ReadAndWrite);
}

#[given(expr = "the next key is limited to a tournament")]
fn limited_to_a_tournament(world: &mut KeepingAccounts) {
    world.keys_made.tournament = Some(TournamentId::mint().value().to_owned());
}

#[given(expr = "the next key is to make {int} requests a minute")]
fn to_make_a_minute(world: &mut KeepingAccounts, count: u32) {
    world.keys_made.per_minute = Some(f64::from(count));
}

#[given(expr = "the next key is to make {int} requests a day")]
fn to_make_a_day(world: &mut KeepingAccounts, count: u32) {
    world.keys_made.per_day = Some(f64::from(count));
}

/// Made by the account itself, through the store, as making a key would keep it. A refusal is kept
/// for the scenario rather than failing the step.
///
/// # Panics
///
/// Where no account was registered at `address`, where `address` is not an email address, where the
/// account cannot be read back or kept, or where the limits given or the key's name are refused.
/// Otherwise never in practice: only where `Account::create_api_key` does, and it says why it does
/// not.
#[given(expr = "the account for {string} makes the key {string}")]
#[when(expr = "the account for {string} makes the key {string}")]
async fn makes_the_key(world: &mut KeepingAccounts, address: String, name: String) {
    world.the_account_for(&address).await;
    let id = ApiKeyId::mint();
    let usual = ApiKeyLimits::usual();
    let limits = ApiKeyLimits::new(
        world.keys_made.per_minute.unwrap_or(usual.per_minute()),
        world.keys_made.per_day.unwrap_or(usual.per_day()),
    )
    .expect("limits");
    let scope = world.keys_made.scope.take().unwrap_or(ApiKeyScope::Read);
    let tournament = world.keys_made.tournament.clone();
    let hash = CryptoApiKeys.hash(&name);
    let mut account = world.the_account().await;
    match account.create_api_key(
        &id,
        &hash,
        &ApiKeyLabel::new(&name).expect("a label"),
        scope,
        tournament.as_deref(),
        &limits,
        world.moment(),
    ) {
        Ok(()) => {
            world.keys_made.ids.insert(name, id);
            world.keep(account, None).await;
        }
        Err(refused) => world.failure = Some(refused.code().to_owned()),
    }
}

#[given(expr = "the new limit is {int} requests a minute")]
fn new_limit_a_minute(world: &mut KeepingAccounts, count: u32) {
    world.keys_made.new_per_minute = Some(f64::from(count));
}

#[given(expr = "the new limit is {int} requests a day")]
fn new_limit_a_day(world: &mut KeepingAccounts, count: u32) {
    world.keys_made.new_per_day = Some(f64::from(count));
}

/// Changed by somebody the scenario does not name, since who may change them is for changing them
/// to say.
///
/// # Panics
///
/// Where no key called `name` was made, where no new limit a minute or a day was given, where the
/// limits are refused, where no account has been registered or it cannot be read back, or where the
/// account refuses the change. Otherwise never in practice: only where
/// `Account::change_api_key_limits` does, and it says why it does not.
#[given(expr = "the limits of the key {string} are changed")]
#[when(expr = "the limits of the key {string} are changed")]
async fn limits_changed(world: &mut KeepingAccounts, name: String) {
    let id = world.key_id(&name);
    let limits = ApiKeyLimits::new(
        world
            .keys_made
            .new_per_minute
            .expect("No new limit a minute was given."),
        world
            .keys_made
            .new_per_day
            .expect("No new limit a day was given."),
    )
    .expect("limits");
    world
        .change(|account, at| {
            account
                .change_api_key_limits(&id, &limits, &AccountId::mint(), at)
                .expect("changed");
        })
        .await;
}

/// Revokes the key the scenario calls `name`, as the account registered at `address`.
///
/// # Panics
///
/// Where no key called `name` was made, where no account was registered at `address` or it cannot
/// be read back, or where the account refuses to revoke the key. Otherwise never in practice: only
/// where `Account::revoke_api_key` does, and it says why it does not.
#[given(expr = "the account for {string} revokes the key {string}")]
#[when(expr = "the account for {string} revokes the key {string}")]
async fn revokes_the_key(world: &mut KeepingAccounts, address: String, name: String) {
    let id = world.key_id(&name);
    world.the_account_for(&address).await;
    world
        .change(|account, at| account.revoke_api_key(&id, at).expect("revoked"))
        .await;
}

/// Looks for the key the scenario calls `name` in the read model, by its hash.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or where looking for it fails.
#[when(expr = "the key {string} is looked for")]
async fn looked_for(world: &mut KeepingAccounts, name: String) {
    let by_api_key = world.by_api_key();
    let hash = CryptoApiKeys.hash(&name);
    let found = world
        .request(|| async { by_api_key.find_by_hash(&hash).await })
        .await
        .expect("looked");
    world.keys_made.found = found.into();
}

/// The events of the first account kept named `kind`, about the key `name`, projected again.
///
/// # Panics
///
/// Where no account was kept, no key called `name` was made, nothing keeps accounts yet, or reading
/// the events or projecting them fails.
async fn projected_again(world: &mut KeepingAccounts, kind: &str, name: &str) {
    let first = world.kept_at(1);
    let key = world.key_id(name).value().to_owned();
    let store = Arc::clone(&world.keeping().store);
    let by_api_key = world.by_api_key();
    world
        .request(|| async {
            let again: Vec<Event> = store
                .events(first.value())
                .await?
                .into_iter()
                .filter(|event| event.name() == kind)
                .filter(|event| match event {
                    Event::ApiKeyCreated(made) => made.key_id == key,
                    Event::ApiKeyLimitsChanged(changed) => changed.key_id == key,
                    Event::ApiKeyRevoked(revoked) => revoked.key_id == key,
                    _ => false,
                })
                .collect();
            by_api_key.project(first.value(), 9, &again).await
        })
        .await
        .expect("projected");
}

/// Projects the making of the key `name` into the read model again.
///
/// # Panics
///
/// As `projected_again` does: where no account was kept, no key called `name` was made, nothing
/// keeps accounts yet, or reading the events or projecting them fails.
#[when(expr = "the making of the key {string} is projected again")]
async fn making_again(world: &mut KeepingAccounts, name: String) {
    projected_again(world, "account-api-key-created", &name).await;
}

/// Projects the change to the limits of the key `name` into the read model again.
///
/// # Panics
///
/// As `projected_again` does: where no account was kept, no key called `name` was made, nothing
/// keeps accounts yet, or reading the events or projecting them fails.
#[when(expr = "the limits of the key {string} are projected again")]
async fn limits_again(world: &mut KeepingAccounts, name: String) {
    projected_again(world, "account-api-key-limits-changed", &name).await;
}

/// Projects the revoking of the key `name` into the read model again.
///
/// # Panics
///
/// As `projected_again` does: where no account was kept, no key called `name` was made, nothing
/// keeps accounts yet, or reading the events or projecting them fails.
#[when(expr = "the revoking of the key {string} is projected again")]
async fn revoking_again(world: &mut KeepingAccounts, name: String) {
    projected_again(world, "account-api-key-revoked", &name).await;
}

/// Notes every row of the table of keys, to be compared with later.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or where the database cannot be reached or does not take the
/// query.
#[given(expr = "the rows of the table of keys are noted")]
async fn rows_noted(world: &mut KeepingAccounts) {
    world.keys_made.noted = world.key_rows().await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet.
async fn rebuild(world: &mut KeepingAccounts, streams: &[AccountId]) {
    let store = Arc::clone(&world.keeping().store);
    let by_api_key = world.by_api_key();
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            by_api_key.clear().await?;
            for (stream, events) in &read {
                by_api_key
                    .rebuild_from_stream(stream.value(), events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Rebuilds the read model from the events of every account kept, in the order they were kept.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the API key read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, &streams).await;
}

/// Rebuilds the read model from no events at all.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the API key read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut KeepingAccounts) {
    rebuild(world, &[]).await;
}

/// Rebuilds the read model from the events of every account kept, the newest first.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the API key read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut KeepingAccounts) {
    let streams: Vec<AccountId> = world.kept.iter().rev().cloned().collect();
    rebuild(world, &streams).await;
}

/// Checks a key was found.
///
/// # Panics
///
/// Where nothing has been looked for yet, or no key was found.
#[then(expr = "a key is found")]
fn a_key_is_found(world: &mut KeepingAccounts) {
    world.found_key();
}

/// Checks a key was looked for and none was found.
///
/// # Panics
///
/// Where nothing has been looked for yet, or a key was found.
#[then(expr = "no key is found")]
fn no_key_is_found(world: &mut KeepingAccounts) {
    assert_eq!(
        world.keys_made.found,
        Lookup::NothingFound,
        "A key was found."
    );
}

/// Checks the key found belongs to the account last registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, where no account was registered at it, where nothing
/// has been looked for or no key was found, or where the key belongs to another account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key found belongs to the account for {string}")]
fn belongs_to(world: &mut KeepingAccounts, address: String) {
    let id = world
        .registered_for(&address)
        .last()
        .cloned()
        .expect("an account");
    assert_eq!(world.found_key().account, id);
}

/// Checks the key found may read.
///
/// # Panics
///
/// Where nothing has been looked for yet, or no key was found.
#[then(expr = "the key found may read")]
fn found_may_read(world: &mut KeepingAccounts) {
    // Every key that works may read: being found is being let read.
    world.found_key();
}

/// Checks the key found may write.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found may not
/// write.
#[then(expr = "the key found may write")]
fn found_may_write(world: &mut KeepingAccounts) {
    assert!(world.found_key().may_write);
}

/// Checks the key found may not write.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found may write.
#[then(expr = "the key found may not write")]
fn found_may_not_write(world: &mut KeepingAccounts) {
    assert!(!world.found_key().may_write);
}

/// Checks the key found is limited to the tournament the scenario's key was limited to.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found is limited
/// otherwise.
#[then(expr = "the key found is limited to that tournament")]
fn limited_to_that(world: &mut KeepingAccounts) {
    assert_eq!(world.found_key().tournament, world.keys_made.tournament);
}

/// Checks the key found is limited to no tournament.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found is limited
/// to a tournament.
#[then(expr = "the key found is limited to no tournament")]
fn limited_to_none(world: &mut KeepingAccounts) {
    assert_eq!(world.found_key().tournament, None);
}

/// Checks the key found may make `count` requests a minute.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found may make
/// another number.
#[then(expr = "the key found may make {int} requests a minute")]
fn found_a_minute(world: &mut KeepingAccounts, count: i64) {
    assert_eq!(world.found_key().per_minute, count);
}

/// Checks the key found may make `count` requests a day.
///
/// # Panics
///
/// Where nothing has been looked for yet, where no key was found, or where the key found may make
/// another number.
#[then(expr = "the key found may make {int} requests a day")]
fn found_a_day(world: &mut KeepingAccounts, count: i64) {
    assert_eq!(world.found_key().per_day, count);
}

/// Checks the table of keys holds `count` rows.
///
/// # Panics
///
/// Where nothing keeps accounts yet, where the database cannot be reached or does not take the
/// query, or where it holds another number of rows.
#[then(expr = "the table of keys holds {int} row(s)")]
async fn holds_rows(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(world.key_rows().await.len(), count);
}

/// Checks the row of the key `name` was last changed at the moment `at`.
///
/// # Panics
///
/// Where no key called `name` was made, where `at` is not a moment, where nothing keeps accounts
/// yet, where the database cannot be reached or does not take the query, or where the row was last
/// changed at another moment or is not there.
#[then(expr = "the row of the key {string} was last changed at {string}")]
async fn last_changed_at(world: &mut KeepingAccounts, name: String, at: String) {
    let id = world.key_id(&name).value().to_owned();
    let millis = world
        .rows_bound(
            "select (extract(epoch from changed_at) * 1000)::bigint::text from accounts_by_api_key where key_id = $1",
            &id,
        )
        .await;
    assert_eq!(millis, [moment(&at).to_millis().to_string()]);
}

/// Checks no row of the table of keys holds `text`.
///
/// # Panics
///
/// Where nothing keeps accounts yet, where the database cannot be reached or does not take the
/// query, or where a row holds `text`.
#[then(expr = "no row of the table of keys contains {string}")]
async fn no_row_contains(world: &mut KeepingAccounts, text: String) {
    for row in world.key_rows().await {
        assert!(!row.contains(&text), "A row holds it: {row}");
    }
}

/// Checks the rows of the table of keys are as they were when they were noted.
///
/// # Panics
///
/// Where nothing keeps accounts yet, where the database cannot be reached or does not take the
/// query, or where the rows have changed.
#[then(expr = "the rows of the table of keys are as they were noted")]
async fn as_noted(world: &mut KeepingAccounts) {
    assert_eq!(world.key_rows().await, world.keys_made.noted);
}
