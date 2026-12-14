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
/// folder, and its catalogue's file by the same name, as the build of the help reads it, and its
/// tag is the one its catalogue is built with.
///
/// # Panics
///
/// Where `folder` is not the folder of a language named below.
pub fn tag_of(folder: &str) -> String {
    match folder {
        "english" => ENGLISH.tag,
        "afrikaans" => AFRIKAANS.tag,
        "czech" => CZECH.tag,
        "egyptian" => EGYPTIAN.tag,
        "german" => GERMAN.tag,
        "greek" => GREEK.tag,
        "latvian" => LATVIAN.tag,
        "norwegian" => NORWEGIAN.tag,
        "portuguese" => PORTUGUESE.tag,
        "spanish" => SPANISH.tag,
        "swedish" => SWEDISH.tag,
        "welsh" => WELSH.tag,
        _ => panic!(
            "There is no language called {folder} in specs/rust/web-units/support/help_folders.rs."
        ),
    }
    .to_owned()
}
