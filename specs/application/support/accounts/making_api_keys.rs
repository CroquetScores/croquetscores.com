//! The steps of making, revoking and listing the keys an app uses in place of a password, over the
//! world of the application's features about accounts: keys made, listed and revoked through the
//! mediator making, revoking or listing them is stood up in. Included by the steps of making, of
//! revoking and of listing keys.
use croquetscores_application::operations::accounts::api_keys::api_keys_of_account::{
    ApiKeyShown, ApiKeysOfAccount,
};
use croquetscores_application::operations::accounts::api_keys::api_keys_of_every_account::{
    ApiKeyOfAnAccount, ApiKeysOfEveryAccount,
};
use croquetscores_application::operations::accounts::api_keys::create_api_key::CreateApiKey;
use croquetscores_application::operations::accounts::api_keys::revoke_api_key::RevokeApiKey;
use croquetscores_domain::accounts::account::{AccountId, ApiKeyId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Makes a key for `account` with what the scenario gave it, and keeps the key made or why it
    /// was refused.
    ///
    /// # Panics
    ///
    /// Where no label or no scope has been given, no part of the application has been stood up, or
    /// the mediator panics on the request.
    async fn make_a_key(&mut self, account: &str) {
        let command = CreateApiKey::new(
            account,
            self.key_label.as_deref().expect("No label has been given."),
            self.key_scope.as_deref().expect("No scope has been given."),
            self.key_tournament.as_deref(),
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        if let Some(made) = self.answered_or_refused(outcome) {
            self.keys_made.0.push((made.id, made.key));
        }
    }

    /// The id and the key of the last key made.
    ///
    /// # Panics
    ///
    /// Where no key was made.
    fn key_made(&self) -> &(String, String) {
        self.keys_made.0.last().expect("No key was made.")
    }

    /// The keys the last listing answered.
    ///
    /// # Panics
    ///
    /// Where no keys have been listed.
    fn keys_listed(&self) -> &[ApiKeyShown] {
        self.keys_listed
            .as_deref()
            .expect("No keys have been listed.")
    }

    /// The first key the last listing answered.
    ///
    /// # Panics
    ///
    /// Where no key was listed, or no keys have been listed.
    fn first_key(&self) -> &ApiKeyShown {
        self.keys_listed().first().expect("No key was listed.")
    }
}

// What the next key is given -----------------------------------------------------------------------

#[given(expr = "the key's label is given as {string}")]
fn the_label(world: &mut Accounts, label: String) {
    world.key_label = Some(label);
}

#[given(expr = "the key's label is given as one {int} letters long")]
fn a_label_this_long(world: &mut Accounts, length: usize) {
    world.key_label = Some("a".repeat(length));
}

#[given(expr = "the key may read")]
fn may_read(world: &mut Accounts) {
    world.key_scope = Some("read".to_owned());
}

#[given(expr = "the key may read and write")]
fn may_read_and_write(world: &mut Accounts) {
    world.key_scope = Some("read-and-write".to_owned());
}

#[given(expr = "the key's scope is given as {string}")]
fn the_scope(world: &mut Accounts, scope: String) {
    world.key_scope = Some(scope);
}

#[given(expr = "the key is for a tournament")]
fn for_a_tournament(world: &mut Accounts) {
    world.key_tournament = Some(TournamentId::mint().value().to_owned());
}

#[given(expr = "the key is for the tournament written as {string}")]
fn for_the_tournament_written_as(world: &mut Accounts, tournament: String) {
    world.key_tournament = Some(tournament);
}

// Making and listing -------------------------------------------------------------------------------

/// Makes a key as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no label or no scope has been given, no part of the
/// application has been stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to the account for {string} makes a key")]
async fn makes_a_key(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.make_a_key(&account).await;
}

/// Makes a key as the account at `address`, and expects it made.
///
/// # Panics
///
/// Where making it was refused, there is no account at `address`, no label or no scope has been
/// given, no part of the application has been stood up, or the mediator panics on the request.
#[given(expr = "the reader signed in to the account for {string} has made a key")]
async fn has_made_a_key(world: &mut Accounts, address: String) {
    makes_a_key(world, address).await;
    assert_eq!(world.failure, None, "Making it was refused.");
}

/// Makes a key as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no label or no scope has been given, no part of the
/// application has been stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to that account makes a key")]
async fn that_account_makes_a_key(world: &mut Accounts) {
    let account = world.account_held();
    world.make_a_key(&account).await;
}

/// Makes a key as an account nobody has.
///
/// # Panics
///
/// Where no label or no scope has been given, no part of the application has been stood up, or the
/// mediator panics on the request.
#[when(expr = "the reader signed in to an account nobody has makes a key")]
async fn nobody_makes_a_key(world: &mut Accounts) {
    world.make_a_key(AccountId::mint().value()).await;
}

/// Makes a key as the account written as `account`.
///
/// # Panics
///
/// Where no label or no scope has been given, no part of the application has been stood up, or the
/// mediator panics on the request.
#[when(expr = "the reader signed in to the account written as {string} makes a key")]
async fn written_as_makes_a_key(world: &mut Accounts, account: String) {
    world.make_a_key(&account).await;
}

/// Lists the keys of the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no part of the application has been stood up, or listing
/// them is refused or the mediator panics on it.
#[when(expr = "the keys of the account for {string} are listed")]
async fn keys_listed(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    let listed = world
        .mediator()
        .query(ApiKeysOfAccount { account })
        .await
        .expect("listed");
    world.keys_listed = Some(listed);
}

// What came of it ----------------------------------------------------------------------------------

/// Checks the last key made carries a key.
///
/// # Panics
///
/// Where it carries none, or no key was made.
#[then(expr = "the answer carries a key")]
fn carries_a_key(world: &mut Accounts) {
    assert!(!world.key_made().1.is_empty(), "It carries no key.");
}

/// Checks how many keys are listed.
///
/// # Panics
///
/// Where another number are listed, or no keys have been listed.
#[then(expr = "the account has {int} key(s)")]
fn has_keys(world: &mut Accounts, count: usize) {
    assert_eq!(world.keys_listed().len(), count);
}

/// Checks no keys are listed.
///
/// # Panics
///
/// Where any are listed, or no keys have been listed.
#[then(expr = "the account has no keys")]
fn has_no_keys(world: &mut Accounts) {
    assert!(
        world.keys_listed().is_empty(),
        "It has {:?}.",
        world.keys_listed()
    );
}

/// Checks the keys listed do not carry the key that was made.
///
/// # Panics
///
/// Where they carry it, no key was made, or no keys have been listed.
#[then(expr = "the list does not carry the key that was made")]
fn list_does_not_carry_it(world: &mut Accounts) {
    let key = world.key_made().1.clone();
    assert!(
        !format!("{:?}", world.keys_listed()).contains(&key),
        "The list carries the key."
    );
}

/// Checks the first key listed is the last one made.
///
/// # Panics
///
/// Where it is another, no key was made, no key was listed, or no keys have been listed.
#[then(expr = "the first key is the one that was made")]
fn the_one_made(world: &mut Accounts) {
    assert_eq!(world.first_key().id, world.key_made().0);
}

// Looked for in the events as they are kept, and in the account as it reads back: the hash of a
// key is kept, and the key must be nowhere.
/// Checks neither the events nor the account of the account at `address` hold the key that was
/// made.
///
/// # Panics
///
/// Where an event or the account holds it, no key was made, there is no account at `address`, no
/// part of the application has been stood up, or reading the events fails.
#[then(expr = "nothing kept for the account for {string} holds the key that was made")]
async fn nothing_kept_holds_it(world: &mut Accounts, address: String) {
    let key = world.key_made().1.clone();
    let account = world.the_account_at(&address).await;
    for (_, data) in world.events_of(account.id()).await {
        assert!(
            !data.to_string().contains(&key),
            "An event holds it: {data}"
        );
    }
    assert!(
        !format!("{:?}", account.api_keys()).contains(&key),
        "The account holds it."
    );
}

/// Checks the last thing the account at `address` recorded is a key being made.
///
/// # Panics
///
/// Where it recorded something else last, or nothing, there is no account at `address`, no part of
/// the application has been stood up, or reading the events fails.
#[then(expr = "the last thing the account for {string} recorded is a key being made")]
async fn last_is_a_key(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let events = world.events_of(&id).await;
    assert_eq!(
        events.last().map(|(name, _)| name.as_str()),
        Some("account-api-key-created")
    );
}

/// Checks the second key made differs from the first in its id and its key.
///
/// # Panics
///
/// Where other than two keys were made, or the two share an id or a key.
#[then(expr = "the second key made is not the first")]
fn second_is_not_first(world: &mut Accounts) {
    assert_eq!(
        world.keys_made.0.len(),
        2,
        "{} keys were made.",
        world.keys_made.0.len()
    );
    assert_ne!(world.keys_made.0[0].0, world.keys_made.0[1].0);
    assert_ne!(world.keys_made.0[0].1, world.keys_made.0[1].1);
}

/// Checks the label of the first key listed.
///
/// # Panics
///
/// Where it is labelled otherwise, no key was listed, or no keys have been listed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first key is labelled {string}")]
fn labelled(world: &mut Accounts, label: String) {
    assert_eq!(world.first_key().label, label);
}

/// Checks the first key listed may read.
///
/// # Panics
///
/// Where it may not, no key was listed, or no keys have been listed.
#[then(expr = "the first key may read")]
fn first_may_read(world: &mut Accounts) {
    assert!(world.first_key().may_read);
}

/// Checks the first key listed may write.
///
/// # Panics
///
/// Where it may not, no key was listed, or no keys have been listed.
#[then(expr = "the first key may write")]
fn first_may_write(world: &mut Accounts) {
    assert!(world.first_key().may_write);
}

/// Checks the first key listed may not write.
///
/// # Panics
///
/// Where it may, no key was listed, or no keys have been listed.
#[then(expr = "the first key may not write")]
fn first_may_not_write(world: &mut Accounts) {
    assert!(!world.first_key().may_write);
}

/// Checks the first key listed is not limited to a tournament.
///
/// # Panics
///
/// Where it is, no key was listed, or no keys have been listed.
#[then(expr = "the first key is not limited to a tournament")]
fn not_limited(world: &mut Accounts) {
    assert_eq!(world.first_key().tournament, None);
}

/// Checks the first key listed is limited to the tournament the key was given.
///
/// # Panics
///
/// Where it is limited to another or to none, no key was listed, or no keys have been listed.
#[then(expr = "the first key is limited to that tournament")]
fn limited_to_that(world: &mut Accounts) {
    assert_eq!(world.first_key().tournament, world.key_tournament);
}

/// Checks how many requests a minute the first key listed may make.
///
/// # Panics
///
/// Where it may make another number, no key was listed, or no keys have been listed.
#[then(expr = "the first key may make {int} requests a minute")]
fn per_minute(world: &mut Accounts, count: u32) {
    assert!((world.first_key().per_minute - f64::from(count)).abs() < f64::EPSILON);
}

/// Checks how many requests a day the first key listed may make.
///
/// # Panics
///
/// Where it may make another number, no key was listed, or no keys have been listed.
#[then(expr = "the first key may make {int} requests a day")]
fn per_day(world: &mut Accounts, count: u32) {
    assert!((world.first_key().per_day - f64::from(count)).abs() < f64::EPSILON);
}

/// Checks the moment the first key listed was made at.
///
/// # Panics
///
/// Where it was made at another, `at` cannot be read as a moment, no key was listed, or no keys
/// have been listed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first key was made at {string}")]
fn made_at(world: &mut Accounts, at: String) {
    assert_eq!(world.first_key().made_at, moment(&at).to_iso_string());
}

/// Checks how many requests a minute the second key listed may make.
///
/// # Panics
///
/// Where it may make another number, no second key was listed, or no keys have been listed.
#[then(expr = "the second key may make {int} requests a minute")]
fn second_per_minute(world: &mut Accounts, count: u32) {
    let second = world
        .keys_listed()
        .get(1)
        .expect("No second key was listed.");
    assert!((second.per_minute - f64::from(count)).abs() < f64::EPSILON);
}

/// Checks the first key listed is not revoked.
///
/// # Panics
///
/// Where it is, no key was listed, or no keys have been listed.
#[then(expr = "the first key is not revoked")]
fn not_revoked(world: &mut Accounts) {
    assert!(!world.first_key().revoked);
}

// Revoking ----------------------------------------------------------------------------------------

impl Accounts {
    /// Revokes the key `key_id` as `account`, and keeps what was answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the request.
    async fn revoke(&mut self, account: &str, key_id: &str) {
        let command = RevokeApiKey::new(account, key_id, self.moment());
        let outcome = self.mediator().send(command).await;
        let answered = self.answered_or_refused(outcome);
        self.answers.push(answered);
    }

    /// The id of the account at `address`, as a request signed in to it names it.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or no part of the application has been stood up.
    async fn signed_in_as(&self, address: &str) -> String {
        self.the_account_at(address).await.id().value().to_owned()
    }
}

/// Revokes the last key made as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no key was made, no part of the application has been
/// stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to the account for {string} revokes that key")]
async fn revokes_that_key(world: &mut Accounts, address: String) {
    let account = world.signed_in_as(&address).await;
    let (key, _) = world.key_made().clone();
    world.revoke(&account, &key).await;
}

/// Revokes the first key made as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no key was made, no part of the application has been
/// stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to the account for {string} revokes the first key")]
async fn revokes_the_first_key(world: &mut Accounts, address: String) {
    let account = world.signed_in_as(&address).await;
    let (key, _) = world
        .keys_made
        .0
        .first()
        .cloned()
        .expect("No key was made.");
    world.revoke(&account, &key).await;
}

/// Revokes a key that was never made as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no part of the application has been stood up, or the
/// mediator panics on the request.
#[when(expr = "the reader signed in to the account for {string} revokes a key that was never made")]
async fn revokes_a_key_never_made(world: &mut Accounts, address: String) {
    let account = world.signed_in_as(&address).await;
    world.revoke(&account, ApiKeyId::mint().value()).await;
}

/// Revokes the key written as `key` as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no part of the application has been stood up, or the
/// mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} revokes the key written as {string}"
)]
async fn revokes_a_key_written_as(world: &mut Accounts, address: String, key: String) {
    let account = world.signed_in_as(&address).await;
    world.revoke(&account, &key).await;
}

/// Revokes the last key made as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no key was made, no part of the application has been
/// stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to that account revokes that key")]
async fn that_account_revokes_that_key(world: &mut Accounts) {
    let account = world.account_held();
    let (key, _) = world.key_made().clone();
    world.revoke(&account, &key).await;
}

/// Revokes a key that was never made as an account nobody has.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the request.
#[when(expr = "the reader signed in to an account nobody has revokes a key that was never made")]
async fn nobody_revokes(world: &mut Accounts) {
    world
        .revoke(AccountId::mint().value(), ApiKeyId::mint().value())
        .await;
}

/// Revokes a key that was never made as the account written as `account`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the request.
#[when(
    expr = "the reader signed in to the account written as {string} revokes a key that was never made"
)]
async fn written_as_revokes(world: &mut Accounts, account: String) {
    world.revoke(&account, ApiKeyId::mint().value()).await;
}

/// Revokes the last key made as the account at `address`, and expects it revoked.
///
/// # Panics
///
/// Where revoking was refused, there is no account at `address`, no key was made, no part of the
/// application has been stood up, or the mediator panics on the request.
#[given(expr = "the reader signed in to the account for {string} has revoked that key")]
async fn has_revoked_that_key(world: &mut Accounts, address: String) {
    revokes_that_key(world, address).await;
    assert_eq!(world.failure, None, "Revoking was refused.");
}

/// Checks the first key listed is revoked.
///
/// # Panics
///
/// Where it is not, no key was listed, or no keys have been listed.
#[then(expr = "the first key is revoked")]
fn first_revoked(world: &mut Accounts) {
    assert!(world.first_key().revoked);
}

/// Checks the second key listed is not revoked.
///
/// # Panics
///
/// Where it is, no second key was listed, or no keys have been listed.
#[then(expr = "the second key is not revoked")]
fn second_not_revoked(world: &mut Accounts) {
    assert!(
        !world
            .keys_listed()
            .get(1)
            .expect("No second key was listed.")
            .revoked
    );
}

/// Checks the last thing the account at `address` recorded is a key being revoked.
///
/// # Panics
///
/// Where it recorded something else last, or nothing, there is no account at `address`, no part of
/// the application has been stood up, or reading the events fails.
#[then(expr = "the last thing the account for {string} recorded is a key being revoked")]
async fn last_is_a_revoking(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let events = world.events_of(&id).await;
    assert_eq!(
        events.last().map(|(name, _)| name.as_str()),
        Some("account-api-key-revoked")
    );
}

/// Checks how many revokings of a key the account at `address` recorded.
///
/// # Panics
///
/// Where it recorded another number, there is no account at `address`, no part of the application
/// has been stood up, or reading the events fails.
#[then(expr = "the account for {string} has recorded {int} revoking(s) of a key")]
async fn so_many_revokings(world: &mut Accounts, address: String, count: usize) {
    let id = world.the_account_at(&address).await.id().clone();
    let events = world.events_of(&id).await;
    assert_eq!(
        events
            .iter()
            .filter(|(name, _)| name == "account-api-key-revoked")
            .count(),
        count
    );
}

// Listing every account's keys --------------------------------------------------------------------

impl Accounts {
    /// The keys of every account the last listing answered.
    ///
    /// # Panics
    ///
    /// Where the keys of every account have not been listed, or listing them was refused.
    fn of_every_account(&self) -> &[ApiKeyOfAnAccount] {
        self.every_key
            .as_deref()
            .expect("The keys of every account have not been listed.")
    }

    /// The key of every account listed at `position`.
    ///
    /// # Panics
    ///
    /// Where fewer keys were listed, or the keys of every account have not been listed, or listing
    /// them was refused.
    fn of_every_account_at(&self, position: usize) -> &ApiKeyOfAnAccount {
        self.of_every_account()
            .get(position)
            .unwrap_or_else(|| panic!("Not so many keys were listed."))
    }
}

/// The position in the list of the key a step names as first or second.
///
/// # Panics
///
/// Where `which` is neither first nor second.
fn position_of(which: &str) -> usize {
    match which {
        "first" => 0,
        "second" => 1,
        other => panic!("There is no {other} key."),
    }
}

/// Lists the keys of every account as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no part of the application has been stood up, or the
/// mediator panics on the request.
#[when(expr = "the reader signed in to the account for {string} lists the keys of every account")]
async fn lists_every_key(world: &mut Accounts, address: String) {
    let account = world.signed_in_as(&address).await;
    let outcome = world
        .mediator()
        .query(ApiKeysOfEveryAccount { account })
        .await;
    world.every_key = world.answered_or_refused(outcome);
}

/// Checks how many keys of every account are listed.
///
/// # Panics
///
/// Where another number are listed, or the keys of every account have not been listed, or listing
/// them was refused.
#[then(expr = "{int} key(s) is/are listed of every account")]
fn so_many_listed(world: &mut Accounts, count: usize) {
    assert_eq!(world.of_every_account().len(), count);
}

/// Checks the first key of every account listed is the last one made.
///
/// # Panics
///
/// Where it is another, none is listed, no key was made, or the keys of every account have not been
/// listed, or listing them was refused.
#[then(expr = "the first key of every account is the one that was made")]
fn first_of_every_is_made(world: &mut Accounts) {
    assert_eq!(world.of_every_account_at(0).id, world.key_made().0);
}

/// Checks the label of the first key of every account listed.
///
/// # Panics
///
/// Where it is labelled otherwise, none is listed, or the keys of every account have not been
/// listed, or listing them was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first key of every account is labelled {string}")]
fn first_of_every_labelled(world: &mut Accounts, label: String) {
    assert_eq!(world.of_every_account_at(0).label, label);
}

/// Checks whom the key of every account listed in the place `which` names belongs to.
///
/// # Panics
///
/// Where it belongs to someone else, `which` is neither first nor second, no key is listed there,
/// or the keys of every account have not been listed, or listing them was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} key of every account belongs to {string}")]
fn of_every_belongs_to(world: &mut Accounts, which: String, owner: String) {
    assert_eq!(world.of_every_account_at(position_of(&which)).owner, owner);
}

/// Checks the first key of every account listed may read and write.
///
/// # Panics
///
/// Where it may not, none is listed, or the keys of every account have not been listed, or listing
/// them was refused.
#[then(expr = "the first key of every account may write")]
fn first_of_every_may_write(world: &mut Accounts) {
    let key = world.of_every_account_at(0);
    assert!(key.may_read && key.may_write);
}

/// Checks how many requests a minute the first key of every account listed may make.
///
/// # Panics
///
/// Where it may make another number, none is listed, or the keys of every account have not been
/// listed, or listing them was refused.
#[then(expr = "the first key of every account may make {int} requests a minute")]
fn first_of_every_a_minute(world: &mut Accounts, count: u32) {
    assert!((world.of_every_account_at(0).per_minute - f64::from(count)).abs() < f64::EPSILON);
}

/// Checks how many requests a day the first key of every account listed may make.
///
/// # Panics
///
/// Where it may make another number, none is listed, or the keys of every account have not been
/// listed, or listing them was refused.
#[then(expr = "the first key of every account may make {int} requests a day")]
fn first_of_every_a_day(world: &mut Accounts, count: u32) {
    assert!((world.of_every_account_at(0).per_day - f64::from(count)).abs() < f64::EPSILON);
}

/// Checks the moment the first key of every account listed was made at.
///
/// # Panics
///
/// Where it was made at another, `at` cannot be read as a moment, none is listed, or the keys of
/// every account have not been listed, or listing them was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first key of every account was made at {string}")]
fn first_of_every_made_at(world: &mut Accounts, at: String) {
    assert_eq!(
        world.of_every_account_at(0).made_at,
        moment(&at).to_iso_string()
    );
}

/// Checks the two keys of every account listed are in the order of their ids.
///
/// # Panics
///
/// Where other than two are listed, they are not in that order, or the keys of every account have
/// not been listed, or listing them was refused.
#[then(expr = "the keys of every account are listed in the order of their ids")]
fn in_the_order_of_their_ids(world: &mut Accounts) {
    let ids: Vec<&str> = world
        .of_every_account()
        .iter()
        .map(|key| key.id.as_str())
        .collect();
    let mut ordered = ids.clone();
    ordered.sort_unstable();
    assert_eq!(ids.len(), 2, "{} keys were listed.", ids.len());
    assert_eq!(ids, ordered);
}
