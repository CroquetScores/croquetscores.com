//! The steps of `languages.feature`, carried out against the catalogues of
//! `rust/crates/web/src/languages` as they are on disk, and the help beside them in `docs/help`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "support/help_folders.rs"]
#[allow(
    dead_code,
    reason = "the languages' steps read the help's folders their own way, and use only its root"
)]
mod help_folders;

use std::collections::BTreeSet;
use std::fs;

use croquetscores_web::country_order::{MOST_PLAYED_IN, PLAYED_IN_SINCE_2025};
use cucumber::{World, given, then};
use help_folders::root;

/// Nothing is carried from one step to the next: each asks the files as they are.
#[derive(Debug, Default, World)]
struct Languages;

/// The root of the repository.
/// The names in a folder that `keep` gives a name for, in order.
///
/// # Panics
///
/// Where the folder, or an entry in it, cannot be read.
fn named(folder: &str, keep: impl Fn(&fs::DirEntry) -> Option<String>) -> BTreeSet<String> {
    fs::read_dir(root().join(folder))
        .unwrap_or_else(|error| panic!("{folder} could not be read: {error}"))
        .filter_map(|entry| keep(&entry.expect("An entry of the folder could be read.")))
        .collect()
}

/// A catalogue's file is named for its language in English, in small letters and nothing else,
/// which is what tells it from the files beside it that are not catalogues.
fn catalogue_named(entry: &fs::DirEntry, extension: &str) -> Option<String> {
    let name = entry.file_name().into_string().ok()?;
    let language = name.strip_suffix(extension)?;
    let is_a_language =
        !language.is_empty() && language.chars().all(|letter| letter.is_ascii_lowercase());
    is_a_language.then(|| language.to_owned())
}

/// The language files and help folders as they are on disk, since a language that is only
/// registered but not written, or written but not registered, is what this is here to catch.
///
/// # Panics
///
/// As `named` does: where one of the folders of catalogues, or an entry in it, cannot be read.
fn language_files() -> BTreeSet<String> {
    let mut written = named("rust/crates/web/src/languages", |entry| {
        catalogue_named(entry, ".rs")
    });
    // The catalogues are converted one language at a time (issue #1176), and until a language's
    // own is, the TypeScript catalogue it will be converted from stands for it here, so that
    // this feature says of the port what it says of the site while the port is part written.
    // Only for a language still waiting, though: English came with this feature, and a language
    // with a feature of its own in the port has been converted, so each of those is counted by
    // its Rust catalogue or not at all. This goes when the last of them has been converted.
    let converted = named("specs/rust/web-units/languages", |entry| {
        catalogue_named(entry, ".feature")
    });
    written.extend(
        named("src/web/languages", |entry| catalogue_named(entry, ".ts"))
            .into_iter()
            .filter(|language| language != "english" && !converted.contains(language)),
    );
    written
}

/// The folders of the help, one for each language it is written in.
///
/// # Panics
///
/// As `named` does: where `docs/help`, or an entry in it, cannot be read.
fn help_folders() -> BTreeSet<String> {
    named("docs/help", |entry| {
        let is_a_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        is_a_folder.then(|| entry.file_name().into_string().ok())?
    })
}

/// Checks that `name` is a language the site has a catalogue for.
///
/// # Panics
///
/// Where `name` is not a language file, or the folders of catalogues cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the language file {string}")]
fn the_language_file(_: &mut Languages, name: String) {
    assert!(
        language_files().contains(&name),
        "{name} is not a language file."
    );
}

/// Checks that `code` is among the countries tournaments are played in.
///
/// # Panics
///
/// Where `code` is not a country tournaments are played in.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country {string} is one tournaments are played in")]
fn the_country_is_one_tournaments_are_played_in(_: &mut Languages, code: String) {
    assert!(
        MOST_PLAYED_IN
            .iter()
            .chain(&PLAYED_IN_SINCE_2025)
            .any(|played_in| *played_in == code),
        "{code} is not a country tournaments are played in."
    );
}

/// Named as a sentence would name them, "a, b and c", and compared in order once sorted, so that
/// a language named twice is a failure rather than counted once.
///
/// # Panics
///
/// Where the site is not written in exactly the languages named, or the folders of catalogues
/// cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the site is written in ([a-z]+(?:, [a-z]+)* and [a-z]+)$")]
fn the_site_is_written_in(_: &mut Languages, names: String) {
    let mut written: Vec<String> = names
        .split(", ")
        .flat_map(|name| name.split(" and "))
        .map(str::to_owned)
        .collect();
    written.sort();
    assert_eq!(language_files().into_iter().collect::<Vec<_>>(), written);
}

/// Checks that the help has a folder for each language the site is written in, and no other.
///
/// # Panics
///
/// Where the help's folders and the site's languages differ, or a folder of them cannot be read.
#[then(expr = "the help is written in the languages the site is")]
fn the_help_is_written_in_the_languages_the_site_is(_: &mut Languages) {
    assert_eq!(help_folders(), language_files());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Languages::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/languages.feature"
            )),
    );
}
