//! The steps of `crypto_api_keys.feature`, carried out against the keys the site makes. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).
use croquetscores_application::ports::accounts::api_keys::{ApiKeys, MadeApiKey};
use croquetscores_infrastructure::keys::crypto_api_keys::{CryptoApiKeys, PREFIX};
use cucumber::{World, then, when};

#[derive(Default, World)]
struct Keys {
    made: Vec<MadeApiKey>,
    hash: Option<String>,
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Keys")
    }
}

impl Keys {
    /// The first key made.
    ///
    /// # Panics
    ///
    /// Where no key has been made yet.
    fn made(&self) -> &MadeApiKey {
        self.made.first().expect("No key was made.")
    }
}

/// Makes a key, as the site does.
///
/// # Panics
///
/// Where the system has no random numbers to give, as `CryptoApiKeys::make` says.
#[when(expr = "a key is made")]
#[when(expr = "another key is made")]
fn a_key_is_made(world: &mut Keys) {
    world.made.push(CryptoApiKeys.make());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the key {string} is hashed")]
fn the_key_is_hashed(world: &mut Keys, key: String) {
    world.hash = Some(CryptoApiKeys.hash(&key));
}

/// Checks the first key made begins with `start`.
///
/// # Panics
///
/// Where no key has been made, or the key does not begin with `start`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key begins with {string}")]
fn begins_with(world: &mut Keys, start: String) {
    assert!(
        world.made().key.starts_with(&start),
        "It is {}.",
        world.made().key
    );
}

/// Checks the first key made is `length` characters long.
///
/// # Panics
///
/// Where no key has been made, or the key is of another length.
#[then(expr = "the key is {int} characters long")]
fn is_so_long(world: &mut Keys, length: usize) {
    assert_eq!(world.made().key.chars().count(), length);
}

/// Checks the first key made holds nothing but letters, digits, `one` and `other`.
///
/// # Panics
///
/// Where no key has been made, or the key holds any other character.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key holds nothing but letters, digits, {string} and {string}")]
fn holds_nothing_but(world: &mut Keys, one: String, other: String) {
    assert!(
        world
            .made()
            .key
            .chars()
            .all(|character| character.is_ascii_alphanumeric()
                || one.contains(character)
                || other.contains(character)),
        "It is {}.",
        world.made().key
    );
}

/// Checks the two keys made are different.
///
/// # Panics
///
/// Where other than two keys have been made, or the two are the same.
#[then(expr = "the two keys differ")]
fn the_two_differ(world: &mut Keys) {
    assert_eq!(world.made.len(), 2);
    assert_ne!(world.made[0].key, world.made[1].key);
}

/// Checks the hash made of a key is `hash`.
///
/// # Panics
///
/// Where no key has been hashed, or its hash is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the hash is {string}")]
fn the_hash_is(world: &mut Keys, hash: String) {
    assert_eq!(world.hash.as_deref(), Some(hash.as_str()));
}

/// Checks the hash made with the first key is what hashing the key gives.
///
/// # Panics
///
/// Where no key has been made, or the hash made with it is not the key's hash.
#[then(expr = "the hash made with it is the key's hash")]
fn its_own_hash(world: &mut Keys) {
    assert_eq!(world.made().hash, CryptoApiKeys.hash(&world.made().key));
}

/// Checks the hash made with the first key does not hold the key's secret.
///
/// # Panics
///
/// Where no key has been made, the key does not begin with the site's prefix, or the hash holds
/// the secret.
#[then(expr = "the hash made with it does not hold the key")]
fn does_not_hold_it(world: &mut Keys) {
    let made = world.made();
    let secret = made.key.strip_prefix(PREFIX).expect("a key of the site's");
    assert!(!made.hash.contains(secret), "The hash holds the key.");
}

/// What the runner carries out of these steps: `crypto_api_keys.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Keys>("specs/infrastructure/keys/crypto_api_keys.feature")
}
