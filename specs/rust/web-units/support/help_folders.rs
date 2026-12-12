//! What the features about searching the help share: the folders of the help, and the tag of the
//! language each is written in. A steps file brings this in with `#[path]`, as a language's steps
//! bring in `catalogue.rs`, and keeps its own steps, since each feature has a World of its own.
use std::fs;
use std::path::{Path, PathBuf};

use croquetscores_web::languages::afrikaans::AFRIKAANS;
use croquetscores_web::languages::czech::CZECH;
use croquetscores_web::languages::egyptian::EGYPTIAN;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use croquetscores_web::languages::greek::GREEK;
use croquetscores_web::languages::latvian::LATVIAN;
use croquetscores_web::languages::norwegian::NORWEGIAN;
use croquetscores_web::languages::portuguese::PORTUGUESE;
use croquetscores_web::languages::spanish::SPANISH;
use croquetscores_web::languages::swedish::SWEDISH;
use croquetscores_web::languages::welsh::WELSH;

/// The root of the repository, which the help and the languages are found from.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The folders of `docs/help` as they are on disk, a language to each.
///
/// # Panics
///
/// Where `docs/help`, or an entry in it, cannot be read, or where a folder in it is not named in
/// Unicode.
pub fn help_folders() -> Vec<String> {
    let help = root().join("docs/help");
    fs::read_dir(&help)
        .unwrap_or_else(|error| panic!("{} could not be read: {error}", help.display()))
        .map(|entry| entry.expect("An entry of the help could be read."))
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            entry
                .file_name()
                .into_string()
                .expect("A folder of the help is named in Unicode.")
        })
        .collect()
}

/// The tag of the language a folder of the help is written in. A language is named for its
/// folder, and its catalogue's file by the same name, as the build of the help reads it.
///
/// The catalogues are converted to Rust one language at a time (issue #1176). A converted
/// language's tag is the one its Rust catalogue is built with, and until a language's own is
/// converted, the TypeScript catalogue it will be converted from is read for its tag, so that a
/// language need not be in Rust for the way it is searched to be said. A language counts as
/// converted once it has a Rust catalogue or a feature of its own, the second being how
/// `languages.steps.rs` counts it, and one that is and is not named below fails rather than being
/// read from TypeScript, so that its Rust tag cannot differ unseen from the one held here. The
/// TypeScript half goes when the last of them has been converted.
///
/// # Panics
///
/// Where `folder` is not named below but has been converted, where it has no TypeScript catalogue
/// that can be read, or where its TypeScript catalogue says no tag.
pub fn tag_of(folder: &str) -> String {
    match folder {
        "english" => return ENGLISH.tag.to_owned(),
        "afrikaans" => return AFRIKAANS.tag.to_owned(),
        "czech" => return CZECH.tag.to_owned(),
        "egyptian" => return EGYPTIAN.tag.to_owned(),
        "german" => return GERMAN.tag.to_owned(),
        "greek" => return GREEK.tag.to_owned(),
        "latvian" => return LATVIAN.tag.to_owned(),
        "norwegian" => return NORWEGIAN.tag.to_owned(),
        "portuguese" => return PORTUGUESE.tag.to_owned(),
        "spanish" => return SPANISH.tag.to_owned(),
        "swedish" => return SWEDISH.tag.to_owned(),
        "welsh" => return WELSH.tag.to_owned(),
        _ => {}
    }
    let converted = [
        format!("rust/crates/web/src/languages/{folder}.rs"),
        format!("specs/rust/web-units/languages/{folder}.feature"),
    ];
    assert!(
        !converted.iter().any(|file| root().join(file).is_file()),
        "{folder} has been converted, so its tag is to be read from its Rust catalogue in \
         specs/rust/web-units/support/help_folders.rs."
    );
    let catalogue = root().join(format!("src/web/languages/{folder}.ts"));
    let written = fs::read_to_string(&catalogue)
        .unwrap_or_else(|error| panic!("There is no language called {folder}: {error}"));
    // The tag is the line that is the field `tag` and nothing else, so that neither a comment
    // nor another field that ends in "tag" is taken for it.
    let (tag, _) = written
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("tag: \""))
        .and_then(|after| after.split_once('"'))
        .unwrap_or_else(|| panic!("{} says no tag.", catalogue.display()));
    tag.to_owned()
}
