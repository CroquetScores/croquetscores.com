//! The steps of `old_site_password_hasher.feature`, carried out against the old site's hasher. Not
//! a harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (AI.md section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::old_site_password_hasher::OldSitePasswordHasher;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

/// What a scenario of the old site's hasher knows: the hasher, and whether a password matched or
/// what it was refused with.
#[derive(Debug, Default, World)]
struct OldSite {
    hasher: Option<OldSitePasswordHasher>,
    matched: Option<bool>,
    refusal: Option<Refused>,
}

impl OldSite {
    /// Checks `password` against `kept` with the old site's hasher, and keeps whether it matched or
    /// what it was refused with.
    ///
    /// # Panics
    ///
    /// Where there is no old site's hasher yet.
    fn check(&mut self, password: &str, kept: &str) {
        let hasher = self
            .hasher
            .as_ref()
            .expect("There is no old site's hasher.");
        match hasher.check(password, kept) {
            Ok(matched) => self.matched = Some(matched),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }
}

/// Makes the old site's hasher with the site-wide salt `salt`.
///
/// # Panics
///
/// Where the old site's hasher refuses `salt`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the old site's hasher, with the site-wide salt {string}")]
fn the_old_sites_hasher(world: &mut OldSite, salt: String) {
    world.hasher = Some(OldSitePasswordHasher::new(Some(&salt)).expect("a salt"));
}

#[when(expr = "the old site's hasher is made with no site-wide salt")]
fn made_with_no_salt(world: &mut OldSite) {
    world.refusal = OldSitePasswordHasher::new(None).err();
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the old site's hasher is made with the site-wide salt {string}")]
fn made_with_salt(world: &mut OldSite, salt: String) {
    world.refusal = OldSitePasswordHasher::new(Some(&salt)).err();
}

/// Checks `password` against the old hash `kept`.
///
/// # Panics
///
/// Where there is no old site's hasher yet, as `OldSite::check` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "{string} is checked against the old hash {string}")]
fn checked(world: &mut OldSite, password: String, kept: String) {
    world.check(&password, &kept);
}

/// Checks `password`, with each accent made part of its letter, against the old hash `kept`.
///
/// # Panics
///
/// Where there is no old site's hasher yet, as `OldSite::check` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    expr = "{string} with its accent typed as part of the letter is checked against the old hash {string}"
)]
fn checked_as_one_character(world: &mut OldSite, password: String, kept: String) {
    world.check(&password.nfc().collect::<String>(), &kept);
}

/// Checks `password`, with each accent typed after its letter, against the old hash `kept`.
///
/// # Panics
///
/// Where there is no old site's hasher yet, as `OldSite::check` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    expr = "{string} with its accent typed after the letter is checked against the old hash {string}"
)]
fn checked_as_letter_then_accent(world: &mut OldSite, password: String, kept: String) {
    world.check(&password.nfd().collect::<String>(), &kept);
}

/// Reads the old hash `kept` with the old site's hasher, and keeps what it was refused with.
///
/// # Panics
///
/// Where there is no old site's hasher yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the old hash {string} is read")]
fn the_old_hash_is_read(world: &mut OldSite, kept: String) {
    let hasher = world
        .hasher
        .as_ref()
        .expect("There is no old site's hasher.");
    world.refusal = hasher.read(&kept).err();
}

/// Checks the password checked matched.
///
/// # Panics
///
/// Where it did not match, or was refused, or nothing was checked.
#[then(expr = "it matches")]
fn it_matches(world: &mut OldSite) {
    assert_eq!(
        world.matched,
        Some(true),
        "It did not match: {:?}",
        world.refusal
    );
}

/// Checks the password checked did not match.
///
/// # Panics
///
/// Where it matched, or was refused, or nothing was checked.
#[then(expr = "it does not match")]
fn it_does_not_match(world: &mut OldSite) {
    assert_eq!(
        world.matched,
        Some(false),
        "It matched, or was refused: {:?}",
        world.refusal
    );
}

/// Checks what was refused was refused with `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused with another code.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut OldSite, code: String) {
    let refusal = world.refusal.as_ref().expect("It was not refused.");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(OldSite::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/infrastructure/old_site_password_hasher.feature"
    )));
}
