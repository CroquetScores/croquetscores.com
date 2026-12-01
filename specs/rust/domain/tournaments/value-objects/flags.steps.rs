// The steps of flags.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/flags.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use std::collections::BTreeSet;
use std::path::PathBuf;

use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::flags::{Flags, FlagsError};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Worlds {
    files: Vec<String>,
    made: Option<Result<Flags, FlagsError>>,
    found: Option<Flag>,
    checked: usize,
}

impl Worlds {
    fn flags(&self) -> &Flags {
        match self.made.as_ref().expect("no flags were made") {
            Ok(flags) => flags,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }
}

// The folder of images, found from here rather than from wherever the run was started, so
// that the scenarios read the same folder however they are run.
fn images() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets/images")
}

// Every file under assets/images, by its path there, written with forward slashes as a
// flag's relative path is on every system.
fn files_under(folder: &PathBuf, from: &PathBuf, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(folder).expect("the folder of images") {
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

fn files_under_images() -> BTreeSet<String> {
    let folder = images();
    let mut found = BTreeSet::new();
    files_under(&folder, &folder, &mut found);
    found
}

fn flag_at(world: &mut Worlds, position: usize, name: &str) {
    let flags = world.flags().all();
    let flag = flags
        .get(position)
        .unwrap_or_else(|| panic!("there is no flag {}", position + 1));
    assert_eq!(flag.name(), name);
    world.checked = position + 1;
}

#[given(expr = "the file {string}")]
fn the_file(world: &mut Worlds, path: String) {
    world.files.push(path);
}

#[given("the flags there are")]
fn the_flags_there_are(world: &mut Worlds) {
    world.made = Some(Ok(Flags::there_are().clone()));
}

#[when("the flags are made")]
fn the_flags_are_made(world: &mut Worlds) {
    let files: Vec<&str> = world.files.iter().map(String::as_str).collect();
    world.made = Some(Flags::from(&files));
}

#[when(expr = "the flag {string} is found")]
#[then(expr = "the flag {string} is found")]
fn the_flag_is_found(world: &mut Worlds, name: String) {
    let found = world.flags().find(&name).cloned();
    world.found = Some(found.unwrap_or_else(|| panic!("there is no flag {name}")));
}

#[then(expr = "there is a flag {string}")]
fn there_is_a_flag(world: &mut Worlds, name: String) {
    assert!(
        world.flags().find(&name).is_some(),
        "there is no flag {name}"
    );
}

#[then(expr = "there is no flag {string}")]
fn there_is_no_flag(world: &mut Worlds, name: String) {
    assert!(
        world.flags().find(&name).is_none(),
        "there is a flag {name}"
    );
}

#[then(expr = "its relative path is {string}")]
fn its_relative_path_is(world: &mut Worlds, path: String) {
    let found = world.found.as_ref().expect("no flag was found");
    assert_eq!(found.relative_path(), path);
}

#[then(expr = "the first flag is {string}")]
fn the_first_flag_is(world: &mut Worlds, name: String) {
    flag_at(world, 0, &name);
}

#[then(expr = "the second flag is {string}")]
fn the_second_flag_is(world: &mut Worlds, name: String) {
    flag_at(world, 1, &name);
}

#[then(expr = "the third flag is {string}")]
fn the_third_flag_is(world: &mut Worlds, name: String) {
    flag_at(world, 2, &name);
}

#[then("there are no more flags")]
fn there_are_no_more_flags(world: &mut Worlds) {
    assert_eq!(world.flags().all().len(), world.checked);
}

#[then("every image under assets/images is one of them")]
fn every_image_under_assets_images_is_one_of_them(world: &mut Worlds) {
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

#[then("every one of them has its image under assets/images")]
fn every_one_of_them_has_its_image(world: &mut Worlds) {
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

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no flags were made") {
        Ok(_) => panic!("they were made"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value-objects/flags.feature"
    )));
}
