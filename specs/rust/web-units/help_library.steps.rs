//! The steps of `help_library.feature`, carried out against
//! `rust/crates/web/src/help_library.rs`, over a folder of pages and pictures written for each
//! scenario as the build writes them. Not a harness of cargo's: cucumber reads the feature and
//! calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "support/scenario_folders.rs"]
#[allow(
    dead_code,
    reason = "each feature that includes it makes its folders one way or the other"
)]
mod scenario_folders;

// Under a name the steps beneath never use themselves, since the check that nothing beneath names
// the web tier (layers.feature) counts every module a runner of the web tier's has as the web
// tier's.
#[path = "../application/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod scenario_lookup;

use std::fs;
use std::path::PathBuf;

use croquetscores_web::help_library::{HelpLibrary, HelpPage};
use cucumber::{World, given, then, when};
use scenario_folders::a_folder_of_its_own;
use scenario_lookup::Lookup;
use serde_json::json;

/// The help a scenario built in a folder of its own, and what was read from it.
#[derive(Debug, World)]
#[world(init = Self::new)]
struct Built {
    /// Where this scenario's files are: the built help beneath it, in `help/`, and anything that is
    /// not the help beside that.
    folder: PathBuf,
    unbuilt: bool,
    read: Lookup<HelpPage>,
    picture_read: Lookup<Vec<u8>>,
}

impl Built {
    fn new() -> Self {
        Self {
            folder: a_folder_of_its_own("help-library"),
            unbuilt: false,
            read: Lookup::NotLookedFor,
            picture_read: Lookup::NotLookedFor,
        }
    }

    fn help(&self) -> PathBuf {
        self.folder.join("help")
    }

    /// The help as the site is told where it is: a folder that is not there, where it was never
    /// built.
    fn library(&self) -> HelpLibrary {
        HelpLibrary::in_folder(if self.unbuilt {
            self.folder.join("not-built")
        } else {
            self.help()
        })
    }

    /// The page that was read, or `None` where there was none to read.
    ///
    /// # Panics
    ///
    /// Where the scenario has asked for no page to be read.
    fn page_read(&self) -> Option<&HelpPage> {
        self.read.expect_looked_for("No page was asked to be read.")
    }
}

/// Writes `content` to `file`, making the folders it is in.
///
/// # Panics
///
/// Where `file` is in no folder, or the folder cannot be made, or the file cannot be written.
fn write(file: &PathBuf, content: &str) {
    fs::create_dir_all(file.parent().expect("A file is written in a folder."))
        .expect("The folder of a file could be made.");
    fs::write(file, content).expect("A file could be written.");
}

/// Writes a page of the built help in the language with `tag`, called `title`.
///
/// # Panics
///
/// As `write` does: where the page cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {string} page {string} called {string}")]
fn the_built_help_has(built: &mut Built, tag: String, name: String, title: String) {
    let page = json!({ "title": title, "html": format!("<h1>{title}</h1>") });
    write(
        &built.help().join(tag).join(format!("{name}.json")),
        &page.to_string(),
    );
}

/// Adds to a page of the built help the day it says it was released.
///
/// # Panics
///
/// Where the page has not been written, or what was written is not a page, or it cannot be
/// written again.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the {string} page {string} says it was released on {string}")]
fn the_page_says_it_was_released(built: &mut Built, tag: String, name: String, released: String) {
    let file = built.help().join(tag).join(format!("{name}.json"));
    let mut page: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(&file)
            .expect("The page is written before it says when it was released."),
    )
    .expect("A page written by these steps is JSON.");
    page["released"] = json!(released);
    write(&file, &page.to_string());
}

/// Writes a page outside the built help, which no page of the help should reach.
///
/// # Panics
///
/// As `write` does: where the file cannot be written.
#[given(expr = "a file {string} beside the built help")]
fn a_file_beside_the_built_help(built: &mut Built, name: String) {
    let page = json!({ "title": "Secret", "html": "<h1>Secret</h1>" });
    write(&built.folder.join(name), &page.to_string());
}

#[given("the help was never built")]
fn the_help_was_never_built(built: &mut Built) {
    built.unbuilt = true;
}

/// Reads the page called `name` in the language with `tag`.
///
/// # Panics
///
/// Where the page is there and cannot be read, as `HelpLibrary::page` says.
#[when(expr = "the {string} page {string} is read")]
async fn the_page_is_read(built: &mut Built, tag: String, name: String) {
    let read = built
        .library()
        .page(&tag, &name)
        .await
        .expect("The page could be read, or was not there.");
    built.read = read.into();
}

/// Checks the title of the page read.
///
/// # Panics
///
/// Where the page read is not called `title`, or no page was read, or none was asked for.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page read is called {string}")]
fn the_page_read_is_called(built: &mut Built, title: String) {
    assert_eq!(
        built.page_read().map(|page| page.title.as_str()),
        Some(title.as_str())
    );
}

/// Checks the day the page read says it was released.
///
/// # Panics
///
/// Where the page read does not say it was released on `released`, or no page was read, or none
/// was asked for.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page read says it was released on {string}")]
fn the_page_read_says_it_was_released(built: &mut Built, released: String) {
    assert_eq!(
        built.page_read().and_then(|page| page.released.as_deref()),
        Some(released.as_str())
    );
}

/// Checks that the page read says nothing of when it was released.
///
/// # Panics
///
/// Where the page read says when it was released, or no page was read, or none was asked for.
#[then("the page read does not say when it was released")]
fn the_page_read_does_not_say_when(built: &mut Built) {
    let page = built.page_read().expect("A page was read.");
    assert_eq!(page.released, None);
}

/// Checks that there was no page to read.
///
/// # Panics
///
/// Where a page was read, or none was asked for.
#[then("no page is read")]
fn no_page_is_read(built: &mut Built) {
    assert_eq!(built.page_read(), None);
}

/// A picture of each language says which it is, so that one language's is told from another's.
fn picture_of(tag: &str) -> Vec<u8> {
    format!("the {tag} picture").into_bytes()
}

/// Writes a picture of the built help in the language with `tag`.
///
/// # Panics
///
/// Where the folder of the picture cannot be made, or the picture cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {string} picture {string}")]
fn the_built_help_has_the_picture(built: &mut Built, tag: String, name: String) {
    let file = built.help().join("images").join(&tag).join(name);
    fs::create_dir_all(file.parent().expect("A picture is in a folder."))
        .expect("The folder of a picture could be made.");
    fs::write(&file, picture_of(&tag)).expect("A picture could be written.");
}

/// Reads the picture called `name` in the language with `tag`.
///
/// # Panics
///
/// Where the picture is there and cannot be read, as `HelpLibrary::image` says.
#[when(expr = "the {string} picture {string} is read")]
async fn the_picture_is_read(built: &mut Built, tag: String, name: String) {
    let read = built
        .library()
        .image(&tag, &name)
        .await
        .expect("The picture could be read, or was not there.");
    built.picture_read = read.into();
}

/// The picture that was read, or `None` where there was none to read.
///
/// # Panics
///
/// Where the scenario has asked for no picture to be read.
fn picture_read(built: &Built) -> Option<&Vec<u8>> {
    built
        .picture_read
        .expect_looked_for("No picture was asked to be read.")
}

/// Checks that the picture read is the one of the language with `tag`.
///
/// # Panics
///
/// Where the picture read is another, or none was read, or none was asked for.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the picture read is the {string} one")]
fn the_picture_read_is(built: &mut Built, tag: String) {
    assert_eq!(picture_read(built), Some(&picture_of(&tag)));
}

/// Checks that there was no picture to read.
///
/// # Panics
///
/// Where a picture was read, or none was asked for.
#[then("no picture is read")]
fn no_picture_is_read(built: &mut Built) {
    assert_eq!(picture_read(built), None);
}

fn main() {
    // On a runtime of tokio's, which what reads a page is. Run to the end and say what happened,
    // and fail when a step has no definition, since a scenario that quietly did nothing would
    // read as one that passed. Each scenario's folder is taken away once it has run.
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(
            Built::cucumber()
                .fail_on_skipped()
                .after(|_, _, _, _, built| {
                    Box::pin(async move {
                        if let Some(built) = built {
                            let _ = fs::remove_dir_all(&built.folder);
                        }
                    })
                })
                .run_and_exit(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../specs/rust/web-units/help_library.feature"
                )),
        );
}
