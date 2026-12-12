//! The steps of `help_search_configurations.feature`, carried out against
//! `rust/crates/web/src/help_search_configurations.rs`, and the help as it is on disk in
//! `docs/help`. Not a harness of cargo's: cucumber reads the feature and calls these, and there
//! are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
// Under a name the steps beneath never use themselves, since the check that nothing beneath names
// the web tier (layers.feature) counts every module a runner of the web tier's has as the web
// tier's.
#[path = "../application/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod scenario_lookup;

use std::collections::BTreeMap;

use croquetscores_web::help_search_configurations::{HelpSearchRules, help_search_rules_of};
use cucumber::{World, given, then, when};

#[path = "support/help_folders.rs"]
mod help_folders;

use help_folders::{help_folders, tag_of};
use scenario_lookup::Lookup;

/// The language a scenario asked for, the folders of the help, and how each is to be searched.
#[derive(Debug, Default, World)]
struct Searching {
    asked: Option<String>,
    chosen: Lookup<HelpSearchRules>,
    folders: Vec<String>,
    chosen_for_each: BTreeMap<String, Option<HelpSearchRules>>,
}

impl Searching {
    /// The way chosen to search the language asked for, or `None` where it has none.
    ///
    /// # Panics
    ///
    /// Where no way to search has been chosen.
    fn chosen(&self) -> Option<HelpSearchRules> {
        self.chosen
            .expect_looked_for("No way to search was chosen.")
            .copied()
    }
}

#[given(expr = "the help language {string}")]
fn the_help_language(world: &mut Searching, name: String) {
    world.asked = Some(name);
}

/// Chooses the way to search the help in the language asked for.
///
/// # Panics
///
/// Where no language was asked for, or it is not the folder of a language, as `tag_of` says.
#[when(expr = "the way to search it is chosen")]
fn the_way_to_search_it_is_chosen(world: &mut Searching) {
    let name = world.asked.as_deref().expect("No language was asked for.");
    world.chosen = help_search_rules_of(&tag_of(name)).into();
}

/// Checks the rules the help is searched by.
///
/// # Panics
///
/// Where the help is not searched by the rules of `rules`, or no way to search has been chosen.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the help is searched by the rules of {string}")]
fn the_help_is_searched_by_the_rules_of(world: &mut Searching, rules: String) {
    assert_eq!(
        world.chosen().map(HelpSearchRules::as_str),
        Some(rules.as_str())
    );
}

/// Checks that the help is searched by its words as they are written, with no rules of a language.
///
/// # Panics
///
/// Where the help is searched another way, or no way to search has been chosen.
#[then(expr = "the help is searched by words as they are written")]
fn the_help_is_searched_by_words_as_they_are_written(world: &mut Searching) {
    assert_eq!(world.chosen(), Some(HelpSearchRules::Simple));
}

/// Reads the folders of the help as they are on disk.
///
/// # Panics
///
/// Where `docs/help`, or an entry in it, cannot be read, or a folder is not named in Unicode, as
/// `help_folders` says.
#[given(expr = "the folders of the help")]
fn the_folders_of_the_help(world: &mut Searching) {
    world.folders = help_folders();
}

/// Chooses the way to search the help in the language of each folder.
///
/// # Panics
///
/// Where a folder is not that of a language, as `tag_of` says.
#[when(expr = "the way to search each is chosen")]
fn the_way_to_search_each_is_chosen(world: &mut Searching) {
    world.chosen_for_each = world
        .folders
        .iter()
        .map(|folder| (folder.clone(), help_search_rules_of(&tag_of(folder))))
        .collect();
}

/// Checks that the help in the language of every folder has a way to be searched.
///
/// # Panics
///
/// Where no folder was looked at, or a folder has no way to be searched.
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
