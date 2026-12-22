//! The steps of `help/synonyms.feature`, carried out against
//! `src/crates/web/src/help/synonyms.rs`, the lists kept for each language in
//! `src/crates/web/src/languages/help_synonyms`, and the help as it is on disk in `docs/help`. Not
//! a harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
use crate::help_folders;
use std::collections::BTreeSet;
use std::sync::LazyLock;

use croquetscores_web::help::synonyms::{ExpandedQuestion, expand_question, help_synonyms_of};
use cucumber::{World, given, then, when};
use regex::Regex;

use help_folders::{help_folders, tag_of};

/// The question a scenario asked, the synonyms it gave, and what the question was expanded to.
#[derive(Debug, Default, World)]
struct SynonymsAsked {
    asked: Option<String>,
    synonyms: Vec<(String, String)>,
    question: Option<String>,
    expanded: Option<ExpandedQuestion>,
    folders: Vec<String>,
    with_a_list: BTreeSet<String>,
}

impl SynonymsAsked {
    /// The question asked.
    ///
    /// # Panics
    ///
    /// Where no question was asked.
    fn question(&self) -> &str {
        self.question.as_deref().expect("No question was asked.")
    }

    /// What the question was expanded to.
    ///
    /// # Panics
    ///
    /// Where no question has been expanded.
    fn expanded(&self) -> &ExpandedQuestion {
        self.expanded.as_ref().expect("No question was expanded.")
    }
}

#[given(expr = "the help language {string}")]
fn the_help_language(world: &mut SynonymsAsked, name: String) {
    world.asked = Some(name);
}

#[given(expr = "the synonym {string} for {string}")]
fn the_synonym_for(world: &mut SynonymsAsked, first: String, second: String) {
    world.synonyms.push((first, second));
}

#[given(expr = "the question {string}")]
fn the_question(world: &mut SynonymsAsked, question: String) {
    world.question = Some(question);
}

/// Expands the question by the synonyms the scenario gave.
///
/// # Panics
///
/// Where no question was asked.
#[when(expr = "the question is expanded")]
fn the_question_is_expanded(world: &mut SynonymsAsked) {
    let synonyms: Vec<(&str, &str)> = world
        .synonyms
        .iter()
        .map(|(first, second)| (first.as_str(), second.as_str()))
        .collect();
    world.expanded = Some(expand_question(world.question(), &synonyms));
}

/// The list kept for the language a scenario named with "the help language". Asked for by its own
/// step and not merged into the one above, so that a scenario giving a synonym of its own is not
/// changed by what the list comes to hold. A scenario that names no language, or one with no list,
/// is an error and not an empty list, which is a different thing.
///
/// # Panics
///
/// Where no language was asked for, or it is not the folder of a language, as `tag_of` says, or
/// it has no list of synonyms, or no question was asked.
#[when(expr = "the question is expanded by the list kept for the language")]
fn the_question_is_expanded_by_the_list_kept_for_the_language(world: &mut SynonymsAsked) {
    let name = world.asked.as_deref().expect("No language was asked for.");
    let kept = help_synonyms_of(&tag_of(name))
        .unwrap_or_else(|| panic!("{name} has no list of synonyms."));
    world.expanded = Some(expand_question(world.question(), kept));
}

/// Checks that `searched` is among the words searched for.
///
/// # Panics
///
/// Where `searched` is not among them, or no question has been expanded.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the words searched for include {string}")]
fn the_words_searched_for_include(world: &mut SynonymsAsked, searched: String) {
    let words = &world.expanded().words;
    assert!(
        words.contains(&searched),
        "{searched} is not among {}.",
        words.join(", ")
    );
}

/// Checks that `searched` is not among the words searched for.
///
/// # Panics
///
/// Where `searched` is among them, or no question has been expanded.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the words searched for do not include {string}")]
fn the_words_searched_for_do_not_include(world: &mut SynonymsAsked, searched: String) {
    let words = &world.expanded().words;
    assert!(
        !words.contains(&searched),
        "{searched} is among {}.",
        words.join(", ")
    );
}

/// Checks that the question was expanded to nothing to search for.
///
/// # Panics
///
/// Where there are words to search for, or the query is not empty, or no question has been
/// expanded.
#[then(expr = "there are no words to search for")]
fn there_are_no_words_to_search_for(world: &mut SynonymsAsked) {
    assert_eq!(world.expanded().words, Vec::<String>::new());
    assert_eq!(world.expanded().query, "");
}

/// A symbol reaching Postgres in a query is an error, or worse a different question. What is
/// accepted is that none of them is left in what is sent. Marks are let through as letters are,
/// since a word keeps them (in some scripts they are the vowels) and none is a symbol of the
/// search. Words joined by "or" and nothing else: two quoted words side by side would be read as
/// one.
static ACCEPTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^('[\p{L}\p{M}\p{N}]+'( \| '[\p{L}\p{M}\p{N}]+')*)?$")
        .expect("The pattern is a regular expression.")
});

/// Checks that what is sent to the search holds nothing but quoted words joined by "or".
///
/// # Panics
///
/// Where what is sent holds anything else, or no question has been expanded.
#[then(expr = "the question is accepted")]
fn the_question_is_accepted(world: &mut SynonymsAsked) {
    let query = &world.expanded().query;
    assert!(ACCEPTED.is_match(query), "{query} is not accepted.");
}

/// Reads the folders of the help as they are on disk.
///
/// # Panics
///
/// Where `docs/help`, or an entry in it, cannot be read, or a folder is not named in Unicode, as
/// `help_folders` says.
#[given(expr = "the folders of the help")]
fn the_folders_of_the_help(world: &mut SynonymsAsked) {
    world.folders = help_folders();
}

/// Looks for the list of synonyms kept for the language of each folder.
///
/// # Panics
///
/// Where a folder is not that of a language, as `tag_of` says.
#[when(expr = "the synonyms of each are looked for")]
fn the_synonyms_of_each_are_looked_for(world: &mut SynonymsAsked) {
    world.with_a_list = world
        .folders
        .iter()
        .filter(|folder| help_synonyms_of(&tag_of(folder)).is_some())
        .cloned()
        .collect();
}

/// Checks that the language of every folder has a list of synonyms.
///
/// # Panics
///
/// Where no folder was looked at, or a folder has no list.
#[then(expr = "every folder has a list of synonyms")]
fn every_folder_has_a_list_of_synonyms(world: &mut SynonymsAsked) {
    assert!(!world.folders.is_empty(), "No folder was looked at.");
    for folder in &world.folders {
        assert!(world.with_a_list.contains(folder), "{folder} has no list.");
    }
}

/// What the runner carries out of these steps: `help/synonyms.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<SynonymsAsked>("specs/web-units/help/synonyms.feature")
}
