//! The steps of `characters_in.feature`, carried out against
//! `rust/crates/domain/src/text/characters_in.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::text::{UNICODE_VERSION, characters_in};
use cucumber::{World, then, when};
use unicode_normalization::UnicodeNormalization;

/// The number of characters the scenario counted.
#[derive(Debug, Default, World)]
struct Counting {
    counted: Option<usize>,
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the characters in {string} are counted")]
fn the_characters_in_are_counted(world: &mut Counting, text: String) {
    world.counted = Some(characters_in(&text));
}

/// Counts the characters in `text`, with each accent typed after its letter. Decomposed writes every
/// accented letter as the letter and then its accent, which is how some keyboards type it.
///
/// # Panics
///
/// Where `text` has no accented letter, so typing its accents after their letters changes nothing.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the characters in {string} with its accent typed after the letter are counted")]
fn the_characters_in_with_its_accent_typed_after_the_letter_are_counted(
    world: &mut Counting,
    text: String,
) {
    let typed: String = text.nfd().collect();
    assert_ne!(typed, text, "\"{text}\" has no accent to type after");
    world.counted = Some(characters_in(&typed));
}

/// Checks how many characters were counted.
///
/// # Panics
///
/// Where nothing was counted, or the count is not `count`.
#[then(expr = "there are {int} characters")]
fn there_are_characters(world: &mut Counting, count: usize) {
    assert_eq!(world.counted.expect("nothing was counted"), count);
}

/// Checks the version of Unicode characters are counted by.
///
/// # Panics
///
/// Where the version is not `version`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the version of Unicode it counts by is {string}")]
fn the_version_of_unicode_it_counts_by_is(_world: &mut Counting, version: String) {
    let (major, minor, update) = UNICODE_VERSION;
    assert_eq!(format!("{major}.{minor}.{update}"), version);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Counting::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/text/characters_in.feature"
    )));
}
