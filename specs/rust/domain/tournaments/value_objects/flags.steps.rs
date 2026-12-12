//! The steps of `flags.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/flags.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::flags::{Flags, FlagsError};
use cucumber::{World, given, then, when};

#[path = "../../support/in_order.rs"]
mod in_order;
use in_order::at;

/// The files the scenario named, the flags made of them or why they were refused, the flag it
/// found, and how many it has checked in order.
#[derive(Debug, Default, World)]
struct FlagSets {
    files: Vec<String>,
    made: Option<Result<Flags, FlagsError>>,
    found: Option<Flag>,
    checked: usize,
}

impl FlagSets {
    /// The flags the scenario made.
    ///
    /// # Panics
    ///
    /// Where no flags were made, or they were refused.
    fn flags(&self) -> &Flags {
        match self.made.as_ref().expect("no flags were made") {
            Ok(flags) => flags,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }
}

/// The folder of images, found from here rather than from wherever the run was started, so
/// that the scenarios read the same folder however they are run.
fn images() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets/images")
}

/// Every file under `assets/images`, by its path there, written with forward slashes as a
/// flag's relative path is on every system.
///
/// # Panics
///
/// Where `folder`, or a folder in it, cannot be read, or a file found is not under `from`.
fn files_under(folder: &Path, from: &Path, found: &mut BTreeSet<String>) {
    for entry in fs::read_dir(folder).expect("the folder of images") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files_under(&path, from, found);
        } else {
            let relative = path.strip_prefix(from).expect("under the folder");
            let parts: Vec<String> = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            found.insert(parts.join("/"));
        }
    }
}

/// Every file under `assets/images`, by its path there.
///
/// # Panics
///
/// As `files_under` does: where the folder of images, or a folder in it, cannot be read.
fn files_under_images() -> BTreeSet<String> {
    let folder = images();
    let mut found = BTreeSet::new();
    files_under(&folder, &folder, &mut found);
    found
}

/// Checks that the flag at `position`, counting from 0, is `name`, and counts the flags up to it as
/// checked.
///
/// # Panics
///
/// Where there is no flag at `position`, as `at` says, or it is another, or, as `flags` says, no
/// flags were made or they were refused.
fn flag_at(world: &mut FlagSets, position: usize, name: &str) {
    assert_eq!(at(&world.flags().all(), position, "flag").name(), name);
    world.checked = position + 1;
}

#[given(expr = "the file {string}")]
fn the_file(world: &mut FlagSets, path: String) {
    world.files.push(path);
}

/// Takes the flags there are.
///
/// # Panics
///
/// Where the domain panics on making them, which `Flags::there_are` says is a fault in its list of
/// images.
#[given("the flags there are")]
fn the_flags_there_are(world: &mut FlagSets) {
    world.made = Some(Ok(Flags::there_are().clone()));
}

#[when("the flags are made")]
fn the_flags_are_made(world: &mut FlagSets) {
    let files: Vec<&str> = world.files.iter().map(String::as_str).collect();
    world.made = Some(Flags::new(&files));
}

/// Finds the flag `name`.
///
/// # Panics
///
/// Where there is no flag `name`, or, as `flags` says, no flags were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the flag {string} is found")]
#[then(expr = "the flag {string} is found")]
fn the_flag_is_found(world: &mut FlagSets, name: String) {
    let found = world.flags().find(&name).cloned();
    world.found = Some(found.unwrap_or_else(|| panic!("there is no flag {name}")));
}

/// Checks that there is a flag `name`.
///
/// # Panics
///
/// Where there is none, or, as `flags` says, no flags were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is a flag {string}")]
fn there_is_a_flag(world: &mut FlagSets, name: String) {
    assert!(
        world.flags().find(&name).is_some(),
        "there is no flag {name}"
    );
}

/// Checks that there is no flag `name`.
///
/// # Panics
///
/// Where there is one, or, as `flags` says, no flags were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is no flag {string}")]
fn there_is_no_flag(world: &mut FlagSets, name: String) {
    assert!(
        world.flags().find(&name).is_none(),
        "there is a flag {name}"
    );
}

/// Checks that the image of the flag found is at the relative path `path`.
///
/// # Panics
///
/// Where no flag was found, or its image is at another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its relative path is {string}")]
fn its_relative_path_is(world: &mut FlagSets, path: String) {
    let found = world.found.as_ref().expect("no flag was found");
    assert_eq!(found.relative_path(), path);
}

/// Checks that the first flag is `name`.
///
/// # Panics
///
/// As `flag_at` does: where there is no first flag, or it is another, or, as `flags` says, no flags
/// were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first flag is {string}")]
fn the_first_flag_is(world: &mut FlagSets, name: String) {
    flag_at(world, 0, &name);
}

/// Checks that the second flag is `name`.
///
/// # Panics
///
/// As `flag_at` does: where there is no second flag, or it is another, or, as `flags` says, no
/// flags were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second flag is {string}")]
fn the_second_flag_is(world: &mut FlagSets, name: String) {
    flag_at(world, 1, &name);
}

/// Checks that the third flag is `name`.
///
/// # Panics
///
/// As `flag_at` does: where there is no third flag, or it is another, or, as `flags` says, no flags
/// were made or they were refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the third flag is {string}")]
fn the_third_flag_is(world: &mut FlagSets, name: String) {
    flag_at(world, 2, &name);
}

/// Checks that there are no flags after those checked.
///
/// # Panics
///
/// Where there are more, or, as `flags` says, no flags were made or they were refused.
#[then("there are no more flags")]
fn there_are_no_more_flags(world: &mut FlagSets) {
    assert_eq!(world.flags().all().len(), world.checked);
}

/// Checks that every image under `assets/images` is a flag's.
///
/// # Panics
///
/// Where an image is no flag's, or the folder of images cannot be read, as `files_under_images`
/// says, or, as `flags` says, no flags were made or they were refused.
#[allow(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the domain makes flags only of files ending `.png` in lower case, so an image is one \
              ending that way"
)]
#[then("every image under assets/images is one of them")]
fn every_image_under_assets_images_is_one_of_them(world: &mut FlagSets) {
    let flags = world.flags();
    let missing: Vec<String> = files_under_images()
        .into_iter()
        .filter(|path| path.ends_with(".png"))
        .filter(|path| !flags.all().iter().any(|flag| flag.relative_path() == path))
        .collect();
    assert!(
        missing.is_empty(),
        "these images are no flag's: {missing:?}"
    );
}

/// Checks that every flag has its image under `assets/images`.
///
/// # Panics
///
/// Where a flag has no image there, or the folder of images cannot be read, as `files_under_images`
/// says, or, as `flags` says, no flags were made or they were refused.
#[then("every one of them has its image under assets/images")]
fn every_one_of_them_has_its_image(world: &mut FlagSets) {
    let files = files_under_images();
    let missing: Vec<&str> = world
        .flags()
        .all()
        .into_iter()
        .map(Flag::relative_path)
        .filter(|path| !files.contains(*path))
        .collect();
    assert!(missing.is_empty(), "these flags have no image: {missing:?}");
}

/// Checks that making the flags was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no flags were made, or they were made, or they were refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut FlagSets, code: String) {
    match world.made.as_ref().expect("no flags were made") {
        Ok(_) => panic!("they were made"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(FlagSets::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/flags.feature"
    )));
}
