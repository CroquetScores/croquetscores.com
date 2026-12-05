// The steps of help_search_configurations.feature, carried out against
// rust/crates/web/src/help_search_configurations.rs, and the help as it is on disk in docs/help.
// Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use croquetscores_web::help_search_configurations::{HelpSearchRules, help_search_rules_of};
use croquetscores_web::languages::afrikaans::AFRIKAANS;
use croquetscores_web::languages::czech::CZECH;
use croquetscores_web::languages::egyptian::EGYPTIAN;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Searching {
    asked: Option<String>,
    chosen: Option<Option<HelpSearchRules>>,
    folders: Vec<String>,
    chosen_for_each: BTreeMap<String, Option<HelpSearchRules>>,
}

impl Searching {
    fn chosen(&self) -> Option<HelpSearchRules> {
        self.chosen.expect("No way to search was chosen.")
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

// The tag of the language a folder of the help is written in. A language is named for its
// folder, and its catalogue's file by the same name, as the build of the help reads it.
//
// The catalogues are converted to Rust one language at a time (issue #1176). A converted
// language's tag is the one its Rust catalogue is built with, and until a language's own is
// converted, the TypeScript catalogue it will be converted from is read for its tag, so that a
// language need not be in Rust for the way it is searched to be said. A language counts as
// converted once it has a Rust catalogue or a feature of its own, the second being how
// languages.steps.rs counts it, and one that is and is not named below fails rather than being
// read from TypeScript, so that its Rust tag cannot differ unseen from the one held here. The
// TypeScript half goes when the last of them has been converted.
fn tag_of(folder: &str) -> String {
    match folder {
        "english" => return ENGLISH.tag.to_owned(),
        "afrikaans" => return AFRIKAANS.tag.to_owned(),
        "czech" => return CZECH.tag.to_owned(),
        "egyptian" => return EGYPTIAN.tag.to_owned(),
        "german" => return GERMAN.tag.to_owned(),
        _ => {}
    }
    let converted = [
        format!("rust/crates/web/src/languages/{folder}.rs"),
        format!("specs/rust/web-units/languages/{folder}.feature"),
    ];
    assert!(
        !converted.iter().any(|file| root().join(file).is_file()),
        "{folder} has been converted, so its tag is to be read from its Rust catalogue here."
    );
    let catalogue = root().join(format!("src/web/languages/{folder}.ts"));
    let written = fs::read_to_string(&catalogue)
        .unwrap_or_else(|error| panic!("There is no language called {folder}: {error}"));
    // The tag is the line that is the field `tag` and nothing else, so that neither a comment
    // nor another field that ends in "tag" is taken for it.
    written
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("tag: \""))
        .and_then(|after| after.split_once('"'))
        .map(|(tag, _)| tag.to_owned())
        .unwrap_or_else(|| panic!("{} says no tag.", catalogue.display()))
}

#[given(expr = "the help language {string}")]
fn the_help_language(world: &mut Searching, name: String) {
    world.asked = Some(name);
}

#[when(expr = "the way to search it is chosen")]
fn the_way_to_search_it_is_chosen(world: &mut Searching) {
    let name = world.asked.as_deref().expect("No language was asked for.");
    world.chosen = Some(help_search_rules_of(&tag_of(name)));
}

#[then(expr = "the help is searched by the rules of {string}")]
fn the_help_is_searched_by_the_rules_of(world: &mut Searching, rules: String) {
    assert_eq!(
        world.chosen().map(HelpSearchRules::as_str),
        Some(rules.as_str())
    );
}

#[then(expr = "the help is searched by words as they are written")]
fn the_help_is_searched_by_words_as_they_are_written(world: &mut Searching) {
    assert_eq!(world.chosen(), Some(HelpSearchRules::Simple));
}

#[given(expr = "the folders of the help")]
fn the_folders_of_the_help(world: &mut Searching) {
    let help = root().join("docs/help");
    world.folders = fs::read_dir(&help)
        .unwrap_or_else(|error| panic!("{} could not be read: {error}", help.display()))
        .map(|entry| entry.expect("An entry of the help could be read."))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            entry
                .file_name()
                .into_string()
                .expect("A folder of the help is named in Unicode.")
        })
        .collect();
}

#[when(expr = "the way to search each is chosen")]
fn the_way_to_search_each_is_chosen(world: &mut Searching) {
    world.chosen_for_each = world
        .folders
        .iter()
        .map(|folder| (folder.clone(), help_search_rules_of(&tag_of(folder))))
        .collect();
}

#[then(expr = "every folder has a way to be searched")]
fn every_folder_has_a_way_to_be_searched(world: &mut Searching) {
    assert!(
        !world.chosen_for_each.is_empty(),
        "No folder was looked at."
    );
    for (folder, rules) in &world.chosen_for_each {
        assert!(rules.is_some(), "{folder} has no way to be searched.");
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Searching::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/help_search_configurations.feature"
            )),
    );
}
