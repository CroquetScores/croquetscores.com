//! The steps of `slug.feature`, carried out against `rust/crates/domain/src/text/slug.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::text::{Slug, SlugError};
use cucumber::{World, then, when};

/// The slug the scenario made or read, or why it was refused.
#[derive(Debug, Default, World)]
struct Slugs {
    made: Option<Result<Slug, SlugError>>,
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a slug is made from the name {string}")]
fn a_slug_is_made_from_the_name(world: &mut Slugs, name: String) {
    world.made = Some(Slug::from_name(&name));
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a slug is read from {string}")]
fn a_slug_is_read_from(world: &mut Slugs, written: String) {
    world.made = Some(Slug::from_str(&written));
}

/// Checks how the slug made or read is written.
///
/// # Panics
///
/// Where no slug was made or read, or it was refused, or it is not written `written`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the slug is written {string}")]
fn the_slug_is_written(world: &mut Slugs, written: String) {
    match world.made.as_ref().expect("no slug was made or read") {
        Ok(slug) => assert_eq!(slug.as_str(), written),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
    }
}

/// Checks that the slug was refused, and for breaking which rule.
///
/// # Panics
///
/// Where no slug was made or read, or one was made, or it was refused for breaking another rule
/// than `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Slugs, code: String) {
    match world.made.as_ref().expect("no slug was made or read") {
        Ok(slug) => panic!("a slug was made, {slug}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

/// Makes a slug from a name of two letters with the character `code_point` between them. The
/// character is named as U+ and the code point in hexadecimal, since it cannot be seen or told from
/// another that looks the same.
///
/// # Panics
///
/// Where `code_point` is not written `U+` and hexadecimal digits, or the digits are not a
/// character.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a slug is made from the name with the character {word} between two letters")]
fn a_slug_is_made_with_the_character_between_two_letters(world: &mut Slugs, code_point: String) {
    let digits = code_point
        .strip_prefix("U+")
        .unwrap_or_else(|| panic!("{code_point} is not written U+ and hexadecimal digits"));
    let character = u32::from_str_radix(digits, 16)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or_else(|| panic!("{code_point} is not a character"));
    world.made = Some(Slug::from_name(&format!("a{character}b")));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Slugs::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/text/slug.feature"
    )));
}
