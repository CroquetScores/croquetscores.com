//! The build of the help: the Markdown of docs/help turned into what the site reads
//! (`help_build.feature`), in place of `scripts/build-help.mjs` for the TypeScript site. For each
//! language folder, a JSON file of every page beneath the language's tag, and each language's
//! pictures beneath images/, in a folder for that tag, laid out as `help_library.rs` reads them.
//!
//! Each folder is named for its language's file in `languages/`, and the tag is read from that
//! language rather than written down a second time, so that the help is built under the tag the
//! site asks for it by. The folders are listed here (`language_named`), so a language added to the
//! site is added here too; until it is, the build refuses its folder and says so.
//!
//! It fails, rather than writes what it can, where a page links to a page or shows a picture that
//! is not there: a reader would find that out one click at a time, and nobody else would.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value};

use crate::help_pages::{convert_help_page, help_image_name, help_page_name};
use crate::language::Language;
use crate::languages::{
    afrikaans::AFRIKAANS, czech::CZECH, egyptian::EGYPTIAN, english::ENGLISH, german::GERMAN,
    greek::GREEK, latvian::LATVIAN, norwegian::NORWEGIAN, portuguese::PORTUGUESE, spanish::SPANISH,
    swedish::SWEDISH, welsh::WELSH,
};

/// Why the help was not built.
#[derive(Debug)]
pub enum HelpNotBuilt {
    /// What is wrong with the help as it is written, each said as a line of its own.
    Wrong(Vec<String>),
    /// A file could not be read or written: the file, and why.
    Unreadable(PathBuf, io::Error),
}

impl fmt::Display for HelpNotBuilt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wrong(problems) => formatter.write_str(&problems.join("\n")),
            Self::Unreadable(path, error) => write!(formatter, "{}: {error}", path.display()),
        }
    }
}

/// What says, of a file that could not be read or written, which file it was.
fn at(path: &Path) -> impl FnOnce(io::Error) -> HelpNotBuilt {
    let path = path.to_owned();
    move |error| HelpNotBuilt::Unreadable(path, error)
}

/// The language a folder of the help is written in, by the name of its file in `languages/`.
fn language_named(folder: &str) -> Option<&'static Language> {
    Some(match folder {
        "afrikaans" => &*AFRIKAANS,
        "czech" => &*CZECH,
        "egyptian" => &*EGYPTIAN,
        "english" => &*ENGLISH,
        "german" => &*GERMAN,
        "greek" => &*GREEK,
        "latvian" => &*LATVIAN,
        "norwegian" => &*NORWEGIAN,
        "portuguese" => &*PORTUGUESE,
        "spanish" => &*SPANISH,
        "swedish" => &*SWEDISH,
        "welsh" => &*WELSH,
        _ => return None,
    })
}

/// Every file beneath `directory`, as where it is from there with "/" between folders, in order.
fn files_below(directory: &Path) -> Result<Vec<String>, HelpNotBuilt> {
    let mut files = Vec::new();
    let mut folders = vec![String::new()];
    while let Some(within) = folders.pop() {
        let folder = directory.join(&within);
        for entry in fs::read_dir(&folder).map_err(at(&folder))? {
            let entry = entry.map_err(at(&folder))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if within.is_empty() {
                name
            } else {
                format!("{within}/{name}")
            };
            if entry.file_type().map_err(at(&entry.path()))?.is_dir() {
                folders.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Whether the file is a page, as against a picture. Told by ".md" in small letters, as the name
/// of a page is made by taking ".md" off it (`help_page_name`), so that a file that is not taken
/// for a page there is not taken for one here.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a page is named as help_page_name reads it, in small letters"
)]
fn is_page(file: &str) -> bool {
    file.ends_with(".md")
}

/// Whether the file is a page of what's new, of the help as a whole or of a part of it.
fn is_whats_new(file: &str) -> bool {
    file == "whats-new.md" || file.ends_with("/whats-new.md")
}

/// Builds the help written in `source` into `finished`, and says how many languages it built.
///
/// It is written beside `finished`, in a directory of this run's own so that two runs at once
/// (two test scripts started together, or a build under a running site) cannot delete each other's
/// half-written tree, and then moved into place. The move is two renames, so there is an instant
/// with no help; a request in it is answered as a page that is not there, which a reader's next
/// click puts right.
///
/// # Errors
///
/// Everything wrong with the help as it is written, or a file that could not be read or written.
/// Either way the help that was in `finished` is left as it was.
pub fn build_help(source: &Path, finished: &Path) -> Result<usize, HelpNotBuilt> {
    let built = beside(finished, "building");
    let replaced = beside(finished, "replaced");
    // A run before this one that was stopped part way, and was given the same number by the
    // machine, as a container is on every start, may have left either behind, and the move into
    // place cannot be made over one that is there.
    let _ = fs::remove_dir_all(&built);
    let _ = fs::remove_dir_all(&replaced);

    let outcome = write_help(source, &built).and_then(|languages| {
        put_in_place(&built, finished, &replaced)?;
        Ok(languages)
    });
    // Whatever happened, nothing is left behind to be mistaken for the help: where it was not
    // put in place, the tree written so far is not kept, and the help that was there stays.
    let _ = fs::remove_dir_all(&built);
    let _ = fs::remove_dir_all(&replaced);
    outcome
}

/// Moves the help written in `built` to `finished`, by way of `replaced` for the help that was
/// there, which is put back where the move cannot be made.
fn put_in_place(built: &Path, finished: &Path, replaced: &Path) -> Result<(), HelpNotBuilt> {
    if finished.exists() {
        renamed(finished, replaced).map_err(at(finished))?;
    }
    if let Err(error) = renamed(built, finished) {
        // The help that was there is put back rather than left with none, and what is said is
        // why it could not be replaced, which is what the person who ran the build can mend.
        if replaced.exists() {
            let _ = renamed(replaced, finished);
        }
        return Err(at(finished)(error));
    }
    Ok(())
}

/// A directory beside `finished` named for it, what it is for and this run.
fn beside(finished: &Path, what: &str) -> PathBuf {
    let mut name = finished.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{what}-{}", std::process::id()));
    finished.with_file_name(name)
}

/// Writes the help into `built`, and says how many languages it wrote.
fn write_help(source: &Path, built: &Path) -> Result<usize, HelpNotBuilt> {
    let mut problems = Vec::new();

    // What exists, from the English pages: every other language is held to the same names, since
    // a link in a translation names a file the same way. Help with no English pages has nothing a
    // page can link to.
    let english_folder = source.join("english");
    let english = if english_folder.is_dir() {
        files_below(&english_folder)?
    } else {
        Vec::new()
    };
    let pages_that_exist: BTreeSet<&str> = english
        .iter()
        .filter(|file| is_page(file))
        .map(|file| help_page_name(file))
        .collect();
    let pictures_that_exist: BTreeSet<String> = english
        .iter()
        .filter(|file| !is_page(file))
        .map(|file| help_image_name(file))
        .collect();

    let mut folders = Vec::new();
    for entry in fs::read_dir(source).map_err(at(source))? {
        let entry = entry.map_err(at(source))?;
        if entry.file_type().map_err(at(&entry.path()))?.is_dir() {
            folders.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    folders.sort();

    for folder in &folders {
        let Some(language) = language_named(folder) else {
            problems.push(format!("docs/help/{folder} has no language of that name."));
            continue;
        };
        for file in files_below(&source.join(folder))? {
            let from = source.join(folder).join(&file);
            // A picture is kept under the language that made it, since it shows the site in that
            // language. A language with none of its own is shown English's.
            if !is_page(&file) {
                let picture = built
                    .join("images")
                    .join(language.tag)
                    .join(help_image_name(&file));
                if let Some(parent) = picture.parent() {
                    fs::create_dir_all(parent).map_err(at(parent))?;
                }
                fs::copy(&from, &picture).map_err(at(&from))?;
                continue;
            }
            // Bytes that are not UTF-8 are shown as the character that says so, as the TypeScript
            // build read them, rather than stopping the build: the page is there to be seen and
            // mended.
            let written = fs::read(&from).map_err(at(&from))?;
            let page = convert_help_page(&String::from_utf8_lossy(&written), &file);

            for name in &page.pages_linked_to {
                if !pages_that_exist.contains(name.as_str()) {
                    problems.push(format!(
                        "{folder}/{file} links to \"{name}\", which is not there."
                    ));
                }
            }
            for name in &page.images_shown {
                if !pictures_that_exist.contains(name) {
                    problems.push(format!(
                        "{folder}/{file} shows \"{name}\", which is not there."
                    ));
                }
            }
            if page.title.is_empty() {
                problems.push(format!("{folder}/{file} has no heading to be called by."));
            }
            // The English page of what's new is what the alert goes by (`whats_new.rs`), so one
            // that does not say when it was released would silently never be announced.
            if folder == "english" && is_whats_new(&file) && page.released.is_none() {
                problems.push(format!(
                    "{folder}/{file} does not say when it was released, by a heading \
                     \"## Released 2026-10-13\"."
                ));
            }

            // A folder's index sits as index.json beside its other pages.
            let out = built.join(language.tag).join(format!(
                "{}.json",
                file.strip_suffix(".md").unwrap_or(&file)
            ));
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent).map_err(at(parent))?;
            }
            let mut written = Map::new();
            written.insert("title".to_owned(), Value::from(page.title));
            written.insert("html".to_owned(), Value::from(page.html));
            if let Some(released) = page.released {
                written.insert("released".to_owned(), Value::from(released));
            }
            // For the search of the help to index (`help_pages_to_search.rs`), which reads this
            // file and not the Markdown a second time.
            written.insert("headings".to_owned(), Value::from(page.headings));
            written.insert("text".to_owned(), Value::from(page.text));
            fs::write(&out, Value::Object(written).to_string()).map_err(at(&out))?;
        }
    }

    if problems.is_empty() {
        Ok(folders.len())
    } else {
        Err(HelpNotBuilt::Wrong(problems))
    }
}

/// Renames `from` to `to`. On Windows a folder cannot be renamed while anything holds a file in
/// it open, and a virus scanner, the search indexer or an editor's file watcher will for a moment,
/// on a tree that has just been written, so the rename is tried again for a few seconds, which is
/// longer than any of them keeps it.
fn renamed(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(error) => {
                let held = matches!(
                    error.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::ResourceBusy
                );
                if !held || attempt == 40 {
                    return Err(error);
                }
                attempt += 1;
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
}
