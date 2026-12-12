// The steps of the accounts by the keys that work: keys made, revoked and changed on the world's
// accounts, through the store, looked for in the read model, projected into again and rebuilt. A key
// is named by what a scenario calls it, and its hash made of that name, as the site makes the hash of
// a key. Included by the steps of the read model's feature.
use std::sync::Arc;

use croquetscores_application::api_keys::ApiKeys;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::operations::accounts::api_key_operations::{
    ApiKeyFound, FindsApiKeys as _,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::{AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::crypto_api_keys::CryptoApiKeys;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of, moment};

impl Accounts {
    /// The read model of the accounts by their API keys.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `Accounts::postgres` says.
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
            .as_ref()
            .expect("Nothing was looked for.")
            .as_ref()
            .expect("No key was found.")
    }

    /// Every row of the table of keys, as text, in the order of their hashes.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or the database cannot be reached or does not take the
    /// query, as `Accounts::rows` says.
    async fn key_rows(&self) -> Vec<String> {
        self.rows("select r::text from accounts_by_api_key r order by key_hash")
            .await
    }
}

#[given(expr = "the accounts by API key read model")]
async fn the_read_model(world: &mut Accounts) {
    world.ensure().await;
}

#[given(expr = "the next key may read and write")]
fn may_read_and_write(world: &mut Accounts) {
    world.keys_made.scope = Some(ApiKeyScope::ReadAndWrite);
}

#[given(expr = "the next key is limited to a tournament")]
fn limited_to_a_tournament(world: &mut Accounts) {
    world.keys_made.tournament = Some(TournamentId::mint().value().to_owned());
}

#[given(expr = "the next key is to make {int} requests a minute")]
fn to_make_a_minute(world: &mut Accounts, count: u32) {
    world.keys_made.per_minute = Some(f64::from(count));
}

#[given(expr = "the next key is to make {int} requests a day")]
fn to_make_a_day(world: &mut Accounts, count: u32) {
    world.keys_made.per_day = Some(f64::from(count));
}

// Made by the account itself, through the store, as making a key would keep it. A refusal is kept
// for the scenario rather than failing the step.
#[given(expr = "the account for {string} makes the key {string}")]
#[when(expr = "the account for {string} makes the key {string}")]
async fn makes_the_key(world: &mut Accounts, address: String, name: String) {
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
fn new_limit_a_minute(world: &mut Accounts, count: u32) {
    world.keys_made.new_per_minute = Some(f64::from(count));
}

#[given(expr = "the new limit is {int} requests a day")]
fn new_limit_a_day(world: &mut Accounts, count: u32) {
    world.keys_made.new_per_day = Some(f64::from(count));
}

// Changed by somebody the scenario does not name, since who may change them is for changing them to
// say.
#[given(expr = "the limits of the key {string} are changed")]
#[when(expr = "the limits of the key {string} are changed")]
async fn limits_changed(world: &mut Accounts, name: String) {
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

#[given(expr = "the account for {string} revokes the key {string}")]
#[when(expr = "the account for {string} revokes the key {string}")]
async fn revokes_the_key(world: &mut Accounts, address: String, name: String) {
    let id = world.key_id(&name);
    world.the_account_for(&address).await;
    world
        .change(|account, at| account.revoke_api_key(&id, at).expect("revoked"))
        .await;
}

#[when(expr = "the key {string} is looked for")]
async fn looked_for(world: &mut Accounts, name: String) {
    let by_api_key = world.by_api_key();
    let hash = CryptoApiKeys.hash(&name);
    let found = world
        .request(|| async { by_api_key.find_by_hash(&hash).await })
        .await
        .expect("looked");
    world.keys_made.found = Some(found);
}

/// The events of the first account kept named `kind`, about the key `name`, projected again.
///
/// # Panics
///
/// Where no account was kept, no key called `name` was made, nothing keeps accounts yet, or reading
/// the events or projecting them fails.
async fn projected_again(world: &mut Accounts, kind: &str, name: &str) {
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

#[when(expr = "the making of the key {string} is projected again")]
async fn making_again(world: &mut Accounts, name: String) {
    projected_again(world, "account-api-key-created", &name).await;
}

#[when(expr = "the limits of the key {string} are projected again")]
async fn limits_again(world: &mut Accounts, name: String) {
    projected_again(world, "account-api-key-limits-changed", &name).await;
}

#[when(expr = "the revoking of the key {string} is projected again")]
async fn revoking_again(world: &mut Accounts, name: String) {
    projected_again(world, "account-api-key-revoked", &name).await;
}

#[given(expr = "the rows of the table of keys are noted")]
async fn rows_noted(world: &mut Accounts) {
    world.keys_made.noted = world.key_rows().await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet. Never otherwise in practice: a request being served holds its
/// transaction until it is over, as `AccountsByApiKey::clear` says.
async fn rebuild(world: &mut Accounts, streams: Vec<AccountId>) {
    let store = Arc::clone(&world.keeping().store);
    let by_api_key = world.by_api_key();
    let outcome = world
        .request(|| async {
            by_api_key.clear().await?;
            for stream in &streams {
                let events = store.events(stream.value()).await?;
                by_api_key
                    .rebuild_from_stream(stream.value(), &events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

#[when(expr = "the API key read model is rebuilt from the events")]
async fn rebuilt(world: &mut Accounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

#[when(expr = "the API key read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut Accounts) {
    rebuild(world, Vec::new()).await;
}

#[when(expr = "the API key read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut Accounts) {
    let streams = world.kept.iter().rev().cloned().collect();
    rebuild(world, streams).await;
}

#[then(expr = "a key is found")]
fn a_key_is_found(world: &mut Accounts) {
    world.found_key();
}

#[then(expr = "no key is found")]
fn no_key_is_found(world: &mut Accounts) {
    assert_eq!(world.keys_made.found, Some(None), "A key was found.");
}

#[then(expr = "the key found belongs to the account for {string}")]
async fn belongs_to(world: &mut Accounts, address: String) {
    let id = world
        .registered_for(&address)
        .last()
        .cloned()
        .expect("an account");
    assert_eq!(world.found_key().account, id);
}

#[then(expr = "the key found may read")]
fn found_may_read(world: &mut Accounts) {
    // Every key that works may read: being found is being let read.
    world.found_key();
}

#[then(expr = "the key found may write")]
fn found_may_write(world: &mut Accounts) {
    assert!(world.found_key().may_write);
}

#[then(expr = "the key found may not write")]
fn found_may_not_write(world: &mut Accounts) {
    assert!(!world.found_key().may_write);
}

#[then(expr = "the key found is limited to that tournament")]
fn limited_to_that(world: &mut Accounts) {
    assert_eq!(world.found_key().tournament, world.keys_made.tournament);
}

#[then(expr = "the key found is limited to no tournament")]
fn limited_to_none(world: &mut Accounts) {
    assert_eq!(world.found_key().tournament, None);
}

#[then(expr = "the key found may make {int} requests a minute")]
fn found_a_minute(world: &mut Accounts, count: i64) {
    assert_eq!(world.found_key().per_minute, count);
}

#[then(expr = "the key found may make {int} requests a day")]
fn found_a_day(world: &mut Accounts, count: i64) {
    assert_eq!(world.found_key().per_day, count);
}

#[then(expr = "the table of keys holds {int} row(s)")]
async fn holds_rows(world: &mut Accounts, count: usize) {
    assert_eq!(world.key_rows().await.len(), count);
}

#[then(expr = "the row of the key {string} was last changed at {string}")]
async fn last_changed_at(world: &mut Accounts, name: String, at: String) {
    let id = world.key_id(&name).value().to_owned();
    let millis = world
        .rows_bound(
            "select (extract(epoch from changed_at) * 1000)::bigint::text from accounts_by_api_key where key_id = $1",
            &id,
        )
        .await;
    assert_eq!(millis, [moment(&at).to_millis().to_string()]);
}

#[then(expr = "no row of the table of keys contains {string}")]
async fn no_row_contains(world: &mut Accounts, text: String) {
    for row in world.key_rows().await {
        assert!(!row.contains(&text), "A row holds it: {row}");
    }
}

#[then(expr = "the rows of the table of keys are as they were noted")]
async fn as_noted(world: &mut Accounts) {
    assert_eq!(world.key_rows().await, world.keys_made.noted);
}
