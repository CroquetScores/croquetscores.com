//! The steps of `flag.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/flag.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::flag::{Flag, FlagCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for, expect_made};

type Made = Result<Flag, ValidationError<FlagCode>>;

/// The flag the scenario made, or why it was refused, and the other it compares it with.
#[derive(Debug, Default, World)]
struct FlagsMade {
    made: Option<Made>,
    // The names of the flag a scenario is building and of the other it compares with, kept until
    // their images are given.
    name: Option<String>,
    other_name: Option<String>,
    same: Option<bool>,
    other: Option<Made>,
}

impl FlagsMade {
    /// The flag the scenario made.
    ///
    /// # Panics
    ///
    /// Where no flag was made, or it was refused.
    fn flag(&self) -> &Flag {
        expect_made(self.made.as_ref().expect("no flag was made"))
    }
}

const SOME_IMAGE: &str = "famfamfam/flags/au.png";

#[given(expr = "the flag {string}")]
#[when(expr = "the flag {string} is made")]
fn the_flag_is_made(world: &mut FlagsMade, name: String) {
    world.made = Some(Flag::new(&name, SOME_IMAGE));
    world.name = Some(name);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a flag is made with the relative path {string}")]
#[given(expr = "a flag with the relative path {string}")]
fn a_flag_is_made_with_the_relative_path(world: &mut FlagsMade, path: String) {
    world.made = Some(Flag::new("au", &path));
}

/// Makes the flag named before with its image at `path`.
///
/// # Panics
///
/// Where no flag was named.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its image is at {string}")]
fn its_image_is_at(world: &mut FlagsMade, path: String) {
    let name = world.name.as_deref().expect("no flag was named");
    world.made = Some(Flag::new(name, &path));
}

#[given(expr = "another flag {string}")]
fn another_flag(world: &mut FlagsMade, name: String) {
    world.other_name = Some(name);
}

/// Makes the other flag named before with its image at `path`.
///
/// # Panics
///
/// Where no other flag was named.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the other flag's image is at {string}")]
fn the_other_flags_image_is_at(world: &mut FlagsMade, path: String) {
    let name = world
        .other_name
        .as_deref()
        .expect("no other flag was named");
    world.other = Some(Flag::new(name, &path));
}

/// Compares the flag with the flag `name`.
///
/// # Panics
///
/// As `compare` does: where the flag `name` is refused, or, as `flag` says, no flag was made or it
/// was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with the flag {string}")]
fn it_is_compared_with_the_flag(world: &mut FlagsMade, name: String) {
    world.other = Some(Flag::new(&name, SOME_IMAGE));
    compare(world);
}

/// Compares the flag with the other.
///
/// # Panics
///
/// As `compare` does: where there is no other flag, or it was refused, or, as `flag` says, no flag
/// was made or it was refused.
#[when("they are compared")]
fn they_are_compared(world: &mut FlagsMade) {
    compare(world);
}

/// Compares the flag with the other, and keeps whether they are the same.
///
/// # Panics
///
/// Where there is no other flag, or it was refused, or, as `flag` says, no flag was made or it was
/// refused.
fn compare(world: &mut FlagsMade) {
    let other = match world.other.as_ref().expect("nothing to compare with") {
        Ok(other) => other,
        Err(refusal) => panic!(
            "the other was refused for breaking {}",
            refusal.code().as_str()
        ),
    };
    world.same = Some(world.flag() == other);
}

/// Checks that the flag is written `written`.
///
/// # Panics
///
/// Where it is written otherwise, or, as `flag` says, no flag was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the flag is written {string}")]
fn the_flag_is_written(world: &mut FlagsMade, written: String) {
    assert_eq!(world.flag().to_string(), written);
}

/// Checks that the flag's image is at the relative path `path`.
///
/// # Panics
///
/// Where it is at another, or, as `flag` says, no flag was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its relative path is {string}")]
fn its_relative_path_is(world: &mut FlagsMade, path: String) {
    assert_eq!(world.flag().relative_path(), path);
}

/// Checks that the flags compared are the same flag.
///
/// # Panics
///
/// Where they were not compared, or are different flags.
#[then("they are the same flag")]
fn they_are_the_same_flag(world: &mut FlagsMade) {
    assert_eq!(world.same, Some(true));
}

/// Checks that the flags compared are different flags.
///
/// # Panics
///
/// Where they were not compared, or are the same flag.
#[then("they are different flags")]
fn they_are_different_flags(world: &mut FlagsMade) {
    assert_eq!(world.same, Some(false));
}

/// Checks that the flag, if one was made, was not refused.
///
/// # Panics
///
/// Where the flag was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut FlagsMade) {
    if let Some(made) = &world.made {
        expect_made(made);
    }
}

/// Checks that making the flag was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no flag was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut FlagsMade, code: String) {
    assert_refused_for(world.made.as_ref().expect("no flag was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        FlagsMade::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/flag.feature"
            )),
    );
}
