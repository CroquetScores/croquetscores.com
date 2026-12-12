//! The steps of `flag.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/flag.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::flag::{Flag, FlagCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<Flag, ValidationError<FlagCode>>;

/// The flag the scenario made, or why it was refused, and the other it compares it with.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    // The flag and image a scenario is building, and the other it compares with.
    name: Option<String>,
    path: Option<String>,
    other_name: Option<String>,
    other_path: Option<String>,
    same: Option<bool>,
    other: Option<Made>,
}

impl Worlds {
    /// The flag the scenario made.
    ///
    /// # Panics
    ///
    /// Where no flag was made, or it was refused.
    fn flag(&self) -> &Flag {
        match self.made.as_ref().expect("no flag was made") {
            Ok(flag) => flag,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

const SOME_IMAGE: &str = "famfamfam/flags/au.png";

#[given(expr = "the flag {string}")]
#[when(expr = "the flag {string} is made")]
fn the_flag_is_made(world: &mut Worlds, name: String) {
    world.name = Some(name.clone());
    world.made = Some(Flag::new(&name, SOME_IMAGE));
}

#[when(expr = "a flag is made with the relative path {string}")]
#[given(expr = "a flag with the relative path {string}")]
fn a_flag_is_made_with_the_relative_path(world: &mut Worlds, path: String) {
    world.made = Some(Flag::new("au", &path));
}

/// Makes the flag named before with its image at `path`.
///
/// # Panics
///
/// Where no flag was named.
#[given(expr = "its image is at {string}")]
fn its_image_is_at(world: &mut Worlds, path: String) {
    world.path = Some(path);
    let name = world.name.clone().expect("no flag was named");
    world.made = Some(Flag::new(
        &name,
        world.path.as_deref().unwrap_or(SOME_IMAGE),
    ));
}

#[given(expr = "another flag {string}")]
fn another_flag(world: &mut Worlds, name: String) {
    world.other_name = Some(name);
}

/// Makes the other flag named before with its image at `path`.
///
/// # Panics
///
/// Where no other flag was named.
#[given(expr = "the other flag's image is at {string}")]
fn the_other_flags_image_is_at(world: &mut Worlds, path: String) {
    world.other_path = Some(path);
    let name = world.other_name.clone().expect("no other flag was named");
    world.other = Some(Flag::new(
        &name,
        world.other_path.as_deref().unwrap_or(SOME_IMAGE),
    ));
}

/// Compares the flag with the flag `name`.
///
/// # Panics
///
/// As `compare` does: where the flag `name` is refused, or, as `flag` says, no flag was made or it
/// was refused.
#[when(expr = "it is compared with the flag {string}")]
fn it_is_compared_with_the_flag(world: &mut Worlds, name: String) {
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
fn they_are_compared(world: &mut Worlds) {
    compare(world);
}

/// Compares the flag with the other, and keeps whether they are the same.
///
/// # Panics
///
/// Where there is no other flag, or it was refused, or, as `flag` says, no flag was made or it was
/// refused.
fn compare(world: &mut Worlds) {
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
#[then(expr = "the flag is written {string}")]
fn the_flag_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.flag().to_string(), written);
}

/// Checks that the flag's image is at the relative path `path`.
///
/// # Panics
///
/// Where it is at another, or, as `flag` says, no flag was made or it was refused.
#[then(expr = "its relative path is {string}")]
fn its_relative_path_is(world: &mut Worlds, path: String) {
    assert_eq!(world.flag().relative_path(), path);
}

/// Checks that the flags compared are the same flag.
///
/// # Panics
///
/// Where they were not compared, or are different flags.
#[then("they are the same flag")]
fn they_are_the_same_flag(world: &mut Worlds) {
    assert_eq!(world.same, Some(true));
}

/// Checks that the flags compared are different flags.
///
/// # Panics
///
/// Where they were not compared, or are the same flag.
#[then("they are different flags")]
fn they_are_different_flags(world: &mut Worlds) {
    assert_eq!(world.same, Some(false));
}

/// Checks that the flag, if one was made, was not refused.
///
/// # Panics
///
/// Where the flag was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    if let Some(Err(refusal)) = &world.made {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

/// Checks that making the flag was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no flag was made, or it was made, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no flag was made") {
        Ok(flag) => panic!("it was made, as {flag}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/flag.feature"
    )));
}
