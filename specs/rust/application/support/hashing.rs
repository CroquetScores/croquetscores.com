// The world and the steps of the password hasher's feature, which the argon2 hasher's and the
// imported hasher's features are held to as well, adding steps of their own: so they are written in
// the same words, and each step is defined once, here. What stands behind "a password hasher" is
// for the infrastructure's steps to say (specs/rust/infrastructure/support/hashers.rs), since the
// feature is written for any hasher and these steps may name none. Included by the steps of all
// three features.
use std::sync::Arc;
use std::time::{Duration, Instant};

use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

use crate::opaque::{Behind, Opaque};

// An accented letter as one character, and as the letter followed by the accent: the two spellings
// a keyboard can give the same password.
pub fn as_one_character(password: &str) -> String {
    password.nfc().collect()
}

pub fn as_letter_then_accent(password: &str) -> String {
    password.nfd().collect()
}

#[derive(Debug, Default, World)]
pub struct Hashing {
    pub hasher: Option<Opaque<Arc<dyn PasswordHasher>>>,
    pub behind: Behind,
    password: Option<String>,
    hashes: Vec<String>,
    checked: Option<PasswordCheck>,
    against_the_hash: Option<Duration>,
    against_no_hash: Option<Duration>,
    pub against_a_given_hash: Option<Duration>,
}

impl Hashing {
    pub fn hasher(&self) -> Arc<dyn PasswordHasher> {
        Arc::clone(
            &self
                .hasher
                .as_ref()
                .expect("There is no password hasher.")
                .0,
        )
    }

    pub fn password(&self) -> String {
        self.password.clone().expect("No password has been given.")
    }

    pub fn hash(&self, which: usize) -> String {
        self.hashes
            .get(which)
            .cloned()
            .expect("The password has not been hashed.")
    }

    // Checks, keeping what it found and how long it took.
    pub async fn check(&mut self, password: &str, hash: Option<&str>) -> Duration {
        let hasher = self.hasher();
        let started = Instant::now();
        let checked = hasher.check(password, hash).await.expect("checked");
        let took = started.elapsed();
        self.checked = Some(checked);
        took
    }

    pub fn checked(&self) -> PasswordCheck {
        self.checked.expect("Nothing has been checked.")
    }
}

#[given(expr = "the password {string}")]
fn the_password(world: &mut Hashing, password: String) {
    world.password = Some(password);
}

#[given(expr = "a password of {int} characters ending in {string}")]
fn a_long_password(world: &mut Hashing, length: usize, last: String) {
    world.password = Some(format!(
        "{}{last}",
        "x".repeat(length - last.chars().count())
    ));
}

#[given(expr = "the password {string} with its accent typed as part of the letter")]
fn the_password_as_one_character(world: &mut Hashing, password: String) {
    world.password = Some(as_one_character(&password));
}

#[when(expr = "the password is hashed")]
#[when(expr = "the password is hashed again")]
async fn the_password_is_hashed(world: &mut Hashing) {
    let hash = world
        .hasher()
        .hash(&world.password())
        .await
        .expect("hashed");
    world.hashes.push(hash);
}

#[when(expr = "{string} is checked against the hash")]
async fn checked_against_the_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    let took = world.check(&password, Some(&hash)).await;
    world.against_the_hash = Some(took);
}

#[when(expr = "{string} is checked against the second hash")]
async fn checked_against_the_second_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(1);
    world.check(&password, Some(&hash)).await;
}

#[when(expr = "the same password ending in {string} is checked against the hash")]
async fn the_same_password_ending_in(world: &mut Hashing, last: String) {
    let password = world.password();
    let mut changed: Vec<char> = password.chars().collect();
    changed.pop();
    let changed: String = changed.into_iter().chain(last.chars()).collect();
    let hash = world.hash(0);
    world.check(&changed, Some(&hash)).await;
}

#[when(expr = "{string} with its accent typed after the letter is checked against the hash")]
async fn checked_as_letter_then_accent(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    world
        .check(&as_letter_then_accent(&password), Some(&hash))
        .await;
}

#[when(expr = "{string} is checked against no hash")]
async fn checked_against_no_hash(world: &mut Hashing, password: String) {
    let took = world.check(&password, None).await;
    world.against_no_hash = Some(took);
}

#[when(expr = "{string} is checked against the hash {string}")]
async fn checked_against_a_given_hash(world: &mut Hashing, password: String, hash: String) {
    let took = world.check(&password, Some(&hash)).await;
    world.against_a_given_hash = Some(took);
}

#[then(expr = "it matches")]
fn it_matches(world: &mut Hashing) {
    assert!(world.checked().matches, "It did not match.");
}

#[then(expr = "it does not match")]
fn it_does_not_match(world: &mut Hashing) {
    assert!(!world.checked().matches, "It matched.");
}

#[then(expr = "the hash need not be made again")]
fn need_not_be_made_again(world: &mut Hashing) {
    assert!(
        !world.checked().remake,
        "It says the hash should be made again."
    );
}

#[then(expr = "the hash does not contain {string}")]
fn the_hash_does_not_contain(world: &mut Hashing, password: String) {
    assert!(
        !world.hash(0).contains(&password),
        "The hash holds the password."
    );
}

#[then(expr = "the two hashes differ")]
fn the_two_hashes_differ(world: &mut Hashing) {
    assert_ne!(world.hash(0), world.hash(1));
}

// Half, and not the same: two checks of the same cost on a busy machine differ by a good deal, and
// what this is here to catch is an answer that took next to no time, as one that checked nothing
// would.
#[then(expr = "checking against no hash took at least half as long as checking against the hash")]
fn took_at_least_half_as_long(world: &mut Hashing) {
    let against_hash = world
        .against_the_hash
        .expect("Nothing was checked against the hash.");
    let against_none = world
        .against_no_hash
        .expect("Nothing was checked against no hash.");
    assert!(
        against_none * 2 >= against_hash,
        "No hash took {against_none:?}, and a hash {against_hash:?}."
    );
}
