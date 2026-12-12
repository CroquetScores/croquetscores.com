//! The steps of `email_address.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/email_address.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::accounts::value_objects::email_address::{
    EmailAddress, EmailAddressCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use unicode_normalization::UnicodeNormalization;

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<EmailAddress, ValidationError<EmailAddressCode>>;

const DOMAIN: &str = "@example.com";

/// A well-made address exactly `length` characters long, all of the difference made up
/// before the @.
///
/// # Panics
///
/// Where `length` is too short to hold the domain.
fn address_of(length: usize) -> String {
    let before = length
        .checked_sub(DOMAIN.len())
        .expect("an address that short cannot have the domain after it");
    format!("{}{DOMAIN}", "a".repeat(before))
}

/// The email address the scenario made and the one it compared it with, or why making either
/// was refused.
#[derive(Debug, Default, World)]
struct Addresses {
    made: Option<Made>,
    other: Option<Made>,
}

impl Addresses {
    /// The email address the scenario made, or why making it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario made no email address.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no email address was made")
    }

    /// The email address the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no email address, or making it was refused.
    fn address(&self) -> &EmailAddress {
        match self.made() {
            Ok(address) => address,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    /// The email address the first was compared with.
    ///
    /// # Panics
    ///
    /// Where nothing was compared with the first, or making the other address was refused.
    fn other(&self) -> &EmailAddress {
        self.other
            .as_ref()
            .expect("nothing was compared")
            .as_ref()
            .expect("the other address was refused")
    }
}

/// Makes the email address `written` before what the scenario is about.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the email address {string}")]
fn given_the_email_address(world: &mut Addresses, written: String) {
    world.made = Some(EmailAddress::new(&unescape(&written)));
}

// Each accent typed after its letter, which is how some keyboards type it.
/// Makes the email address `written`, with each accent in it typed after its letter, before what
/// the scenario is about.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says, or it
/// has no accent to type after its letter.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the email address {string} with its accent typed after the letter")]
fn given_the_email_address_with_its_accent_typed_after_the_letter(
    world: &mut Addresses,
    written: String,
) {
    let written = unescape(&written);
    let typed: String = written.nfd().collect();
    assert_ne!(typed, written, "{written} has no accent to type after");
    world.made = Some(EmailAddress::new(&typed));
}

/// Makes the email address `written`.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email address {string} is made")]
fn the_email_address_is_made(world: &mut Addresses, written: String) {
    world.made = Some(EmailAddress::new(&unescape(&written)));
}

/// Makes an email address `length` characters long.
///
/// # Panics
///
/// As `address_of` does: where `length` is too short to hold the domain.
#[when(expr = "an email address of {int} characters is made")]
fn an_email_address_of_characters_is_made(world: &mut Addresses, length: usize) {
    world.made = Some(EmailAddress::new(&address_of(length)));
}

/// Makes an email address `length` characters long, with spaces around it.
///
/// # Panics
///
/// As `address_of` does: where `length` is too short to hold the domain.
#[when(expr = "an email address of {int} characters with spaces around it is made")]
fn an_email_address_with_spaces_around_it_is_made(world: &mut Addresses, length: usize) {
    world.made = Some(EmailAddress::new(&format!("  {}  ", address_of(length))));
}

/// Each accented letter written as one character, two bytes in UTF-8, so the address is
/// fewer characters than it is bytes.
#[when(expr = "an email address of {int} accented letters before the @ is made")]
fn an_email_address_of_accented_letters_is_made(world: &mut Addresses, letters: usize) {
    let composed: String = "\u{e9}".repeat(letters);
    world.made = Some(EmailAddress::new(&format!("{composed}{DOMAIN}")));
}

/// Makes the email address `written` to compare the first with.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with {string}")]
fn it_is_compared_with(world: &mut Addresses, written: String) {
    world.other = Some(EmailAddress::new(&unescape(&written)));
}

fn hash_of(address: &EmailAddress) -> u64 {
    let mut hasher = DefaultHasher::new();
    address.hash(&mut hasher);
    hasher.finish()
}

// Addresses that are the same are found as one wherever they are kept, which is by their
// hash, so the two are asked of that as well.
/// Checks that the two email addresses are the same, and have the same hash.
///
/// # Panics
///
/// Where either address was not made or making it was refused, or they are not the same address, or
/// their hashes differ.
#[then("they are the same address")]
fn they_are_the_same_address(world: &mut Addresses) {
    assert_eq!(world.address(), world.other());
    assert_eq!(hash_of(world.address()), hash_of(world.other()));
}

/// Checks that the two email addresses are not the same.
///
/// # Panics
///
/// Where either address was not made or making it was refused, or they are the same address.
#[then("they are not the same address")]
fn they_are_not_the_same_address(world: &mut Addresses) {
    assert_ne!(world.address(), world.other());
}

/// Checks that the email address made is written `written`.
///
/// # Panics
///
/// Where no email address was made, or making it was refused, or it is written otherwise, or
/// `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is written {string}")]
fn it_is_written(world: &mut Addresses, written: String) {
    assert_eq!(world.address().as_str(), unescape(&written));
}

/// Checks that making the email address was not refused.
///
/// # Panics
///
/// Where no email address was made, or making it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Addresses) {
    let _ = world.address();
}

/// Checks that making the email address was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no email address was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Addresses, code: String) {
    match world.made() {
        Ok(address) => panic!("it was made, as {address}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Addresses::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/accounts/value_objects/email_address.feature"
            )),
    );
}
