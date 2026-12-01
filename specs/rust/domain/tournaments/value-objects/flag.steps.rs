// The steps of flag.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/flag.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::flag::{Flag, FlagCode};
use cucumber::{World, given, then, when};

type Made = Result<Flag, ValidationError<FlagCode>>;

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
    world.made = Some(Flag::from(&name, SOME_IMAGE));
}

#[when(expr = "a flag is made with the relative path {string}")]
#[given(expr = "a flag with the relative path {string}")]
fn a_flag_is_made_with_the_relative_path(world: &mut Worlds, path: String) {
    world.made = Some(Flag::from("au", &path));
}

#[given(expr = "its image is at {string}")]
fn its_image_is_at(world: &mut Worlds, path: String) {
    world.path = Some(path);
    let name = world.name.clone().expect("no flag was named");
    world.made = Some(Flag::from(
        &name,
        world.path.as_deref().unwrap_or(SOME_IMAGE),
    ));
}

#[given(expr = "another flag {string}")]
fn another_flag(world: &mut Worlds, name: String) {
    world.other_name = Some(name);
}

#[given(expr = "the other flag's image is at {string}")]
fn the_other_flags_image_is_at(world: &mut Worlds, path: String) {
    world.other_path = Some(path);
    let name = world.other_name.clone().expect("no other flag was named");
    world.other = Some(Flag::from(
        &name,
        world.other_path.as_deref().unwrap_or(SOME_IMAGE),
    ));
}

#[when(expr = "it is compared with the flag {string}")]
fn it_is_compared_with_the_flag(world: &mut Worlds, name: String) {
    world.other = Some(Flag::from(&name, SOME_IMAGE));
    compare(world);
}

#[when("they are compared")]
fn they_are_compared(world: &mut Worlds) {
    compare(world);
}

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

#[then(expr = "the flag is written {string}")]
fn the_flag_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.flag().to_string(), written);
}

#[then(expr = "its relative path is {string}")]
fn its_relative_path_is(world: &mut Worlds, path: String) {
    assert_eq!(world.flag().relative_path(), path);
}

#[then("they are the same flag")]
fn they_are_the_same_flag(world: &mut Worlds) {
    assert_eq!(world.same, Some(true));
}

#[then("they are different flags")]
fn they_are_different_flags(world: &mut Worlds) {
    assert_eq!(world.same, Some(false));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    if let Some(Err(refusal)) = &world.made {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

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
        "/../../../specs/rust/domain/tournaments/value-objects/flag.feature"
    )));
}
