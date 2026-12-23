//! The world and the steps of the password hasher's feature, which the argon2 hasher's and the
//! imported hasher's features are held to as well, adding steps of their own: so they are written
//! in the same words, and each step is defined once, here. What stands behind "a password hasher"
//! is for the infrastructure's steps to say (`specs/infrastructure/support/passwords/hashers.rs`),
//! since the feature is written for any hasher and these steps may name none. Included by the steps
//! of all three features.
use std::sync::Arc;
use std::time::{Duration, Instant};

use croquetscores_application::ports::accounts::password_hasher::{PasswordCheck, PasswordHasher};
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

use crate::opaque::{Behind, Opaque};

// An accented letter as one character, and as the letter followed by the accent: the two spellings
// a keyboard can give the same password.
/// `password` with each accented letter as one character.
pub fn as_one_character(password: &str) -> String {
    password.nfc().collect()
}

/// `password` with each accented letter as the letter followed by the accent.
pub fn as_letter_then_accent(password: &str) -> String {
    password.nfd().collect()
}

/// The world of the password hasher's feature: the hasher, the password, and what came of hashing
/// and checking it.
#[derive(Debug, Default, World)]
pub struct Hashing {
    /// The hasher the scenario hashes and checks with.
    pub hasher: Option<Opaque<Arc<dyn PasswordHasher>>>,
    /// What the infrastructure stood up behind the hasher, as its steps know it to be.
    pub behind: Behind,
    password: Option<String>,
    hashes: Vec<String>,
    checked: Option<PasswordCheck>,
    against_the_hash: Option<Duration>,
    against_no_hash: Option<Duration>,
    /// How long checking against a hash the scenario wrote took.
    pub against_a_given_hash: Option<Duration>,
}

impl Hashing {
    /// The hasher the scenario hashes and checks with.
    ///
    /// # Panics
    ///
    /// Where there is no password hasher.
    pub fn hasher(&self) -> Arc<dyn PasswordHasher> {
        Arc::clone(
            &self
                .hasher
                .as_ref()
                .expect("There is no password hasher.")
                .0,
        )
    }

    /// The password the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no password has been given.
    pub fn password(&self) -> String {
        self.password.clone().expect("No password has been given.")
    }

    /// The hash made at `which`, the first made being 0.
    ///
    /// # Panics
    ///
    /// Where the password has not been hashed so many times.
    pub fn hash(&self, which: usize) -> String {
        self.hashes
            .get(which)
            .cloned()
            .expect("The password has not been hashed.")
    }

    /// Checks, keeping what it found and how long it took.
    ///
    /// # Panics
    ///
    /// Where there is no password hasher, or the hasher fails to check.
    pub async fn check(&mut self, password: &str, hash: Option<&str>) -> Duration {
        let hasher = self.hasher();
        let started = Instant::now();
        let checked = hasher.check(password, hash).await.expect("checked");
        let took = started.elapsed();
        self.checked = Some(checked);
        took
    }

    /// What the last check found.
    ///
    /// # Panics
    ///
    /// Where nothing has been checked.
    pub fn checked(&self) -> PasswordCheck {
        self.checked.expect("Nothing has been checked.")
    }
}

#[given(expr = "the password {string}")]
fn the_password(world: &mut Hashing, password: String) {
    world.password = Some(password);
}

/// Gives a password of `length` characters, the last of them `last`.
///
/// # Panics
///
/// Where `last` is longer than `length` characters.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a password of {int} characters ending in {string}")]
fn a_long_password(world: &mut Hashing, length: usize, last: String) {
    world.password = Some(format!(
        "{}{last}",
        "x".repeat(length - last.chars().count())
    ));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the password {string} with its accent typed as part of the letter")]
fn the_password_as_one_character(world: &mut Hashing, password: String) {
    world.password = Some(as_one_character(&password));
}

/// Hashes the password the scenario gave.
///
/// # Panics
///
/// Where there is no password hasher, no password has been given, or the hasher fails to hash it.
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

/// Checks `password` against the first hash made, keeping how long it took.
///
/// # Panics
///
/// Where the password has not been hashed, there is no password hasher, or the hasher fails to
/// check.
#[when(expr = "{string} is checked against the hash")]
async fn checked_against_the_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    let took = world.check(&password, Some(&hash)).await;
    world.against_the_hash = Some(took);
}

/// Checks `password` against the second hash made.
///
/// # Panics
///
/// Where the password has not been hashed twice, there is no password hasher, or the hasher fails
/// to check.
#[when(expr = "{string} is checked against the second hash")]
async fn checked_against_the_second_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(1);
    world.check(&password, Some(&hash)).await;
}

/// Checks the password given, its last character changed to `last`, against the first hash made.
///
/// # Panics
///
/// Where no password has been given, it has not been hashed, there is no password hasher, or the
/// hasher fails to check.
#[when(expr = "the same password ending in {string} is checked against the hash")]
async fn the_same_password_ending_in(world: &mut Hashing, last: String) {
    let password = world.password();
    let mut changed: Vec<char> = password.chars().collect();
    changed.pop();
    let changed: String = changed.into_iter().chain(last.chars()).collect();
    let hash = world.hash(0);
    world.check(&changed, Some(&hash)).await;
}

/// Checks `password`, its accents typed after their letters, against the first hash made.
///
/// # Panics
///
/// Where the password has not been hashed, there is no password hasher, or the hasher fails to
/// check.
#[when(expr = "{string} with its accent typed after the letter is checked against the hash")]
async fn checked_as_letter_then_accent(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    world
        .check(&as_letter_then_accent(&password), Some(&hash))
        .await;
}

/// Checks `password` against no hash, keeping how long it took.
///
/// # Panics
///
/// Where there is no password hasher, or the hasher fails to check.
#[when(expr = "{string} is checked against no hash")]
async fn checked_against_no_hash(world: &mut Hashing, password: String) {
    let took = world.check(&password, None).await;
    world.against_no_hash = Some(took);
}

/// Checks `password` against `hash`, keeping how long it took.
///
/// # Panics
///
/// Where there is no password hasher, or the hasher fails to check.
#[when(expr = "{string} is checked against the hash {string}")]
async fn checked_against_a_given_hash(world: &mut Hashing, password: String, hash: String) {
    let took = world.check(&password, Some(&hash)).await;
    world.against_a_given_hash = Some(took);
}

/// Checks the last check found the password matches.
///
/// # Panics
///
/// Where it did not match, or nothing has been checked.
#[then(expr = "it matches")]
fn it_matches(world: &mut Hashing) {
    assert!(world.checked().matches, "It did not match.");
}

/// Checks the last check found the password does not match.
///
/// # Panics
///
/// Where it matched, or nothing has been checked.
#[then(expr = "it does not match")]
fn it_does_not_match(world: &mut Hashing) {
    assert!(!world.checked().matches, "It matched.");
}

/// Checks the last check found the hash need not be made again.
///
/// # Panics
///
/// Where it says the hash should be made again, or nothing has been checked.
#[then(expr = "the hash need not be made again")]
fn need_not_be_made_again(world: &mut Hashing) {
    assert!(
        !world.checked().remake,
        "It says the hash should be made again."
    );
}

/// Checks the first hash made does not hold `password`.
///
/// # Panics
///
/// Where it does, or the password has not been hashed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the hash does not contain {string}")]
fn the_hash_does_not_contain(world: &mut Hashing, password: String) {
    assert!(
        !world.hash(0).contains(&password),
        "The hash holds the password."
    );
}

/// Checks the first two hashes made differ.
///
/// # Panics
///
/// Where they are the same, or the password has not been hashed twice.
#[then(expr = "the two hashes differ")]
fn the_two_hashes_differ(world: &mut Hashing) {
    assert_ne!(world.hash(0), world.hash(1));
}

// Half, and not the same: two checks of the same cost on a busy machine differ by a good deal, and
// what this is here to catch is an answer that took next to no time, as one that checked nothing
// would.
/// Checks checking against no hash took at least half as long as checking against the hash.
///
/// # Panics
///
/// Where it took less, or nothing was checked against the hash or against no hash.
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
