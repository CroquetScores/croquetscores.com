// The steps of knowing who a key belongs to, over the world of the application's features about
// accounts and making keys' steps: keys made through the application, and presented to it as an app
// presents one. Included by the steps of knowing who a key belongs to.
use croquetscores_application::operations::accounts::identify_api_key::{
    ApiKeyIdentified, IdentifyApiKey,
};
use croquetscores_domain::accounts::account::{AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn present(&mut self, key: String) {
        let identified = self
            .mediator()
            .query(IdentifyApiKey { key })
            .await
            .expect("an answer");
        self.identified = Some(identified);
    }

    fn the_key_made(&self, which: usize) -> (String, String) {
        self.keys_made
            .0
            .get(which)
            .cloned()
            .unwrap_or_else(|| panic!("Not so many keys were made."))
    }

    fn that_key(&self) -> (String, String) {
        self.keys_made.0.last().cloned().expect("No key was made.")
    }

    fn identified(&self) -> &ApiKeyIdentified {
        self.identified
            .as_ref()
            .expect("No key was presented.")
            .as_ref()
            .expect("The key is known to nobody.")
    }

    // The key named by its id, changed on the account that made it, by `change`, and kept.
    async fn change_that_key(
        &mut self,
        change: impl FnOnce(
            &mut croquetscores_domain::accounts::account::Account,
            &ApiKeyId,
            croquetscores_domain::read_only_date::ReadOnlyDate,
        ),
    ) {
        let (id, _) = self.that_key();
        let id = ApiKeyId::read(&id).expect("a key's id");
        // The account that made it, among those kept.
        let mut made_it = None;
        for kept in self.kept.clone() {
            let account = self.read_back(&kept).await.expect("read back");
            if account.api_keys().iter().any(|key| key.id == id.value()) {
                made_it = Some(account);
            }
        }
        let mut account = made_it.expect("No account kept made that key.");
        change(&mut account, &id, self.moment());
        self.keep_aside(account).await;
    }
}

// Presenting ---------------------------------------------------------------------------------------

#[when(expr = "that key is presented")]
async fn that_key_is_presented(world: &mut Accounts) {
    let (_, key) = world.that_key();
    world.present(key).await;
}

#[when(expr = "the first key is presented")]
async fn the_first_is_presented(world: &mut Accounts) {
    let (_, key) = world.the_key_made(0);
    world.present(key).await;
}

#[when(expr = "the key {string} is presented")]
async fn the_key_is_presented(world: &mut Accounts, key: String) {
    world.present(key).await;
}

#[when(expr = "that key is presented with its last letter changed")]
async fn changed_by_a_letter(world: &mut Accounts) {
    let (_, mut key) = world.that_key();
    let last = key.pop().expect("a key");
    key.push(if last == 'a' { 'b' } else { 'a' });
    world.present(key).await;
}

// What is done to a key ----------------------------------------------------------------------------

// Revoked through the account, as revoking it would keep it: who may revoke one is for revoking to
// say.
#[given(expr = "that key has been revoked")]
async fn that_key_revoked(world: &mut Accounts) {
    world
        .change_that_key(|account, id, at| account.revoke_api_key(id, at).expect("revoked"))
        .await;
}

#[given(expr = "that key's new limits are {int} requests a minute")]
fn new_a_minute(world: &mut Accounts, count: u32) {
    world.new_per_minute = Some(f64::from(count));
}

#[given(expr = "that key's new limits are {int} requests a day")]
fn new_a_day(world: &mut Accounts, count: u32) {
    world.new_per_day = Some(f64::from(count));
}

// Changed through the account, by somebody the scenario does not name, since who may change them is
// for changing them to say.
#[given(expr = "that key's limits have been changed")]
async fn limits_changed(world: &mut Accounts) {
    let limits = ApiKeyLimits::from(
        world
            .new_per_minute
            .expect("No new limit a minute was given."),
        world.new_per_day.expect("No new limit a day was given."),
    )
    .expect("limits");
    world
        .change_that_key(|account, id, at| {
            account
                .change_api_key_limits(id, &limits, &AccountId::mint(), at)
                .expect("changed");
        })
        .await;
}

#[given(expr = "the kept events are gone")]
async fn the_events_are_gone(world: &mut Accounts) {
    world.keeping().lose_the_events().await;
}

// What came of it ----------------------------------------------------------------------------------

#[then(expr = "the key belongs to the account for {string}")]
fn belongs_to(world: &mut Accounts, address: String) {
    let id = world
        .registered_for(&address)
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("No account was registered for {address}."));
    assert_eq!(world.identified().account, id.value());
}

#[then(expr = "the key may read")]
fn may_read(world: &mut Accounts) {
    assert!(world.identified().may_read);
}

#[then(expr = "the key may write")]
fn may_write(world: &mut Accounts) {
    assert!(world.identified().may_write);
}

#[then(expr = "the key may not write")]
fn may_not_write(world: &mut Accounts) {
    assert!(!world.identified().may_write);
}

#[then(expr = "the key is limited to that tournament")]
fn limited_to_that(world: &mut Accounts) {
    assert_eq!(world.identified().tournament, world.key_tournament);
}

#[then(expr = "the key is not limited to a tournament")]
fn not_limited(world: &mut Accounts) {
    assert_eq!(world.identified().tournament, None);
}

#[then(expr = "the key may make {int} requests a minute")]
fn a_minute(world: &mut Accounts, count: i64) {
    assert_eq!(world.identified().per_minute, count);
}

#[then(expr = "the key may make {int} requests a day")]
fn a_day(world: &mut Accounts, count: i64) {
    assert_eq!(world.identified().per_day, count);
}

#[then(expr = "the key is the first key")]
fn is_the_first(world: &mut Accounts) {
    let (id, _) = world.the_key_made(0);
    assert_eq!(world.identified().key_id, id);
}

#[then(expr = "the key is known to nobody")]
fn known_to_nobody(world: &mut Accounts) {
    assert_eq!(world.identified, Some(None), "It is known.");
}
