//! The steps of `help_pages_to_search.feature`, carried out against
//! `rust/crates/web/src/help_pages_to_search.rs`, over a folder of each scenario's own laid out as
//! the build of the help lays out `dist/help`. Not a harness of cargo's: cucumber reads the feature
//! and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};

use croquetscores_application::help_search_index::{HelpPageToSearch, HelpPagesToSearch};
use croquetscores_web::help_pages_to_search::help_pages_to_search_in;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};

#[path = "support/help_folders.rs"]
#[allow(
    dead_code,
    reason = "Only the tag of a folder is needed here, and not the folders of the help on disk."
)]
mod help_folders;

use help_folders::tag_of;

/// A folder of the scenario's own, laid out as the build lays out `dist/help`, and taken away with
/// the scenario.
#[derive(Debug, World)]
#[world(init = Self::new)]
struct Built {
    directory: PathBuf,
    tags: BTreeSet<String>,
    /// Whether the directory is not there at all, as of a help never built.
    absent: bool,
    listed: Vec<HelpPageToSearch>,
    failed: Option<bool>,
}

static SCENARIOS: AtomicUsize = AtomicUsize::new(0);

impl Built {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "built-help-{}-{}",
            process::id(),
            SCENARIOS.fetch_add(1, Ordering::Relaxed)
        ));
        Self {
            directory,
            tags: BTreeSet::new(),
            absent: false,
            listed: Vec::new(),
            failed: None,
        }
    }

    /// Writes the page or file `name` of the language whose folder is `folder` as `content`. The
    /// page of a folder is written as the build writes it, as `index.json`.
    ///
    /// # Panics
    ///
    /// Where `folder` is not the folder of a language, as `tag_of` says, or the page cannot be
    /// written.
    fn written(&mut self, folder: &str, name: &str, content: &Value) {
        let tag = tag_of(folder);
        let file = self.directory.join(&tag).join(format!("{name}.json"));
        self.tags.insert(tag);
        fs::create_dir_all(file.parent().expect("A page is written in a folder."))
            .expect("The folder of a page could be made.");
        fs::write(&file, content.to_string()).expect("A page could be written.");
    }

    // Where the build wrote the help, or where it would have.
    async fn list(&self) -> Result<Vec<HelpPageToSearch>, String> {
        let directory = if self.absent {
            self.directory.join("not-built")
        } else {
            self.directory.clone()
        };
        let tags: Vec<String> = self.tags.iter().cloned().collect();
        help_pages_to_search_in(directory, move || tags.clone())
            .all()
            .await
            .map_err(|failure| failure.to_string())
    }

    /// The page listed as `name`.
    ///
    /// # Panics
    ///
    /// Where no page is listed as `name`.
    fn listed_as(&self, name: &str) -> &HelpPageToSearch {
        self.listed
            .iter()
            .find(|page| page.name == name)
            .unwrap_or_else(|| panic!("{name} is not listed."))
    }

    fn names_listed(&self) -> Vec<&str> {
        self.listed.iter().map(|page| page.name.as_str()).collect()
    }
}

impl Drop for Built {
    fn drop(&mut self) {
        // Nothing was written where a scenario wrote no page.
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Writes a page of the built help in the language whose folder is `folder`.
///
/// # Panics
///
/// As `written` does: where `folder` is not the folder of a language, or the page cannot be
/// written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {word} page {string}")]
fn the_built_help_has_the_page(world: &mut Built, folder: String, name: String) {
    world.written(
        &folder,
        &name,
        &json!({ "title": name, "html": "", "headings": [], "text": "Words." }),
    );
}

/// Writes a page of the built help, titled `title`, in the language whose folder is `folder`.
///
/// # Panics
///
/// As `written` does: where `folder` is not the folder of a language, or the page cannot be
/// written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {word} page {string} titled {string}")]
fn the_built_help_has_the_page_titled(
    world: &mut Built,
    folder: String,
    name: String,
    title: String,
) {
    world.written(
        &folder,
        &name,
        &json!({ "title": title, "html": "", "headings": [], "text": "Words." }),
    );
}

/// The page as an earlier build wrote it: a title and its HTML, and none of the words kept apart
/// for the search.
///
/// # Panics
///
/// As `written` does: where `folder` is not the folder of a language, or the page cannot be
/// written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {word} page {string} written without its words")]
fn the_built_help_has_the_page_without_its_words(world: &mut Built, folder: String, name: String) {
    world.written(&folder, &name, &json!({ "title": name, "html": "" }));
}

/// Writes a file among the pages of the built help that is not a page.
///
/// # Panics
///
/// As `written` does: where `folder` is not the folder of a language, or the file cannot be
/// written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the built help has the {word} file {string} that is not a page")]
fn the_built_help_has_a_file_that_is_not_a_page(world: &mut Built, folder: String, name: String) {
    world.written(&folder, &name, &json!({ "version": 1 }));
}

#[given(expr = "the built help is not there")]
fn the_built_help_is_not_there(world: &mut Built) {
    world.absent = true;
}

/// Asks the help for the languages whose folders are `first` and `second`.
///
/// # Panics
///
/// As `tag_of` does: where either is not the folder of a language.
#[given(expr = "the help is asked for the languages {string} and {string}")]
fn the_help_is_asked_for_the_languages(world: &mut Built, first: String, second: String) {
    for folder in [first, second] {
        world.tags.insert(tag_of(&folder));
    }
}

/// Lists the pages of the built help to search.
///
/// # Panics
///
/// Where the pages cannot be listed.
#[when(expr = "the pages to search are listed")]
async fn the_pages_to_search_are_listed(world: &mut Built) {
    world.listed = world
        .list()
        .await
        .unwrap_or_else(|failure| panic!("The pages could not be listed: {failure}"));
}

// A failure is kept for the step that names it, rather than thrown.
/// Lists the pages of the built help to search, keeping whether that failed.
#[when(expr = "an attempt is made to list the pages to search")]
async fn an_attempt_is_made_to_list_the_pages_to_search(world: &mut Built) {
    match world.list().await {
        Ok(listed) => {
            world.listed = listed;
            world.failed = Some(false);
        }
        Err(_) => world.failed = Some(true),
    }
}

/// Checks that listing the pages failed.
///
/// # Panics
///
/// Where the pages were listed, or no attempt was made to list them.
#[then(expr = "the pages cannot be listed")]
fn the_pages_cannot_be_listed(world: &mut Built) {
    assert_eq!(world.failed, Some(true), "The pages were listed.");
}

/// Checks that the page `name` is among the pages listed.
///
/// # Panics
///
/// Where `name` is not listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pages listed include {string}")]
fn the_pages_listed_include(world: &mut Built, name: String) {
    assert!(
        world.names_listed().contains(&name.as_str()),
        "{name} is not among {}.",
        world.names_listed().join(", ")
    );
}

/// Checks that the page `name` is not among the pages listed.
///
/// # Panics
///
/// Where `name` is listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pages listed do not include {string}")]
fn the_pages_listed_do_not_include(world: &mut Built, name: String) {
    assert!(
        !world.names_listed().contains(&name.as_str()),
        "{name} is among the pages listed."
    );
}

/// Checks that the page `name` is listed once and only once.
///
/// # Panics
///
/// Where `name` is not listed, or is listed more than once.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pages listed include {string} once")]
fn the_pages_listed_include_once(world: &mut Built, name: String) {
    assert_eq!(
        world
            .names_listed()
            .iter()
            .filter(|listed| **listed == name)
            .count(),
        1
    );
}

/// Checks the title the page `name` is listed with.
///
/// # Panics
///
/// Where the page is not listed titled `title`, or is not listed at all.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page {string} is listed titled {string}")]
fn the_page_is_listed_titled(world: &mut Built, name: String, title: String) {
    assert_eq!(world.listed_as(&name).title, title);
}

/// Checks that the page `name` is listed with no headings.
///
/// # Panics
///
/// Where the page is listed with headings, or is not listed at all.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[allow(
    clippy::assert_is_empty,
    reason = "`assert_eq!` would change the step's failure message"
)]
#[then(expr = "the page {string} is listed with no headings")]
fn the_page_is_listed_with_no_headings(world: &mut Built, name: String) {
    assert!(world.listed_as(&name).headings.is_empty());
}

/// Checks that the page `name` is listed with no text.
///
/// # Panics
///
/// Where the page is listed with text, or is not listed at all.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page {string} is listed with no text")]
fn the_page_is_listed_with_no_text(world: &mut Built, name: String) {
    assert_eq!(world.listed_as(&name).text, "");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Built::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/help_pages_to_search.feature"
    )));
}
