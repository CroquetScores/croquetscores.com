//! The built help, listed for the index to be made from (`help_pages_to_search.feature`): every
//! page of every language that the build of the help wrote, as a file of JSON for each, under a
//! folder for each language named for its tag.
//!
//! The folders are read with the standard library and not with an asynchronous runtime's reader,
//! though they are read where the application waits: the web tier has chosen no runtime yet, and
//! the help is listed once, when the site is started and before it answers anybody, so that
//! nothing else is held up by the wait.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::help_search_index::{HelpPageToSearch, HelpPagesToSearch};
use serde_json::Value;

use crate::help_search_configurations::help_search_rules_of;
use crate::whats_new::alert_kind_of_page;

/// The pages of the languages `tags` names, as `directory` holds them. `tags` is asked each time
/// the pages are listed, as the site's languages are.
///
/// A language the build wrote nothing for has no pages. A help that was never built is not a help
/// with none: it cannot be read, and is said to be, so that the index made from the last help that
/// could be read is not replaced by an empty one (`operations/help/make_help_search_index.rs` in
/// the application).
pub fn help_pages_to_search_in<Tags>(directory: PathBuf, tags: Tags) -> HelpPagesToSearchIn<Tags>
where
    Tags: Fn() -> Vec<String> + Send + Sync,
{
    HelpPagesToSearchIn { directory, tags }
}

/// The built help in a directory, as [`help_pages_to_search_in`] makes it.
///
/// Its `Debug` writes out the folder, and leaves out what says the languages, which is a function.
pub struct HelpPagesToSearchIn<Tags> {
    directory: PathBuf,
    tags: Tags,
}

impl<Tags> fmt::Debug for HelpPagesToSearchIn<Tags> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HelpPagesToSearchIn")
            .field("directory", &self.directory)
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl<Tags> HelpPagesToSearch for HelpPagesToSearchIn<Tags>
where
    Tags: Fn() -> Vec<String> + Send + Sync,
{
    async fn all(&self) -> Result<Vec<HelpPageToSearch>, Failure> {
        // Fails, as reading anything that is not there does, when there is no help.
        fs::read_dir(&self.directory).map_err(|error| unreadable(&self.directory, &error))?;
        let mut pages = Vec::new();
        for tag in (self.tags)() {
            let Some(rules) = help_search_rules_of(&tag) else {
                continue;
            };
            let language = self.directory.join(&tag);
            let mut files = match json_below(&language, "") {
                Ok(files) => files,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(unreadable(&language, &error)),
            };
            // The page of a folder is written beside the folder's other pages as index.json, and a
            // page of the same name written as a file of its own wins, as it does when the page is
            // read. Listed in that order, so that the second is skipped and not a collision. Each
            // in the order of its name besides, so that the same help is always listed alike.
            files.sort_by(|a, b| (is_index(a), a).cmp(&(is_index(b), b)));
            let mut seen: Vec<String> = Vec::new();
            for file in files {
                let name = name_of(&file);
                // What changed in a release answers no question about how to do anything, and
                // would be found for the words of every one of them.
                if alert_kind_of_page(&name).is_some() || seen.contains(&name) {
                    continue;
                }
                let path = language.join(&file);
                // A byte that is not UTF-8 is read as the character that stands for one that
                // cannot be read, as the TypeScript site reads it, so that one stray byte spoils
                // a word of one page and not the search of the whole help.
                let written = fs::read(&path).map_err(|error| unreadable(&path, &error))?;
                let page: Value = serde_json::from_str(&String::from_utf8_lossy(&written))
                    .map_err(|error| format!("{} is not JSON: {error}", path.display()))?;
                // Not a page of the help: nothing else is written among the pages, but one file
                // that is not should not stop the others being searched.
                let Some(title) = page.get("title").and_then(Value::as_str) else {
                    continue;
                };
                seen.push(name.clone());
                pages.push(HelpPageToSearch {
                    tag: tag.clone(),
                    rules: rules.as_str().to_owned(),
                    name,
                    title: title.to_owned(),
                    // A page built before the words were kept has a title and nothing else to
                    // search, which is better than none of the help.
                    headings: page
                        .get("headings")
                        .and_then(Value::as_array)
                        .map_or_default(|headings| {
                            headings
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_owned)
                                .collect()
                        }),
                    text: page
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                });
            }
        }
        Ok(pages)
    }
}

fn unreadable(path: &Path, error: &io::Error) -> Failure {
    format!("{} could not be read: {error}", path.display()).into()
}

// Every file ending in .json below `directory`, by its path from it, its folders parted by "/" on
// every system, since that is how the help's address names a page. `within` is the folder of it
// being read, "" for the whole of it. A name that is not Unicode is no page's, since an address
// could not name it, and is passed over.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the build writes the help's pages as .json, and the TypeScript site compares the \
              name with its case"
)]
fn json_below(directory: &Path, within: &str) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory.join(within))? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let path = if within.is_empty() {
            name.clone()
        } else {
            format!("{within}/{name}")
        };
        if entry.file_type()?.is_dir() {
            found.extend(json_below(directory, &path)?);
        } else if name.ends_with(".json") {
            found.push(path);
        }
    }
    Ok(found)
}

// Whether a file is a folder's own page, by its name and not by how it ends: "reindex.json" is a
// page of its own.
fn is_index(file: &str) -> bool {
    file.rsplit('/').next() == Some("index.json")
}

// A page's file is named as the build wrote it: the page of a folder is the folder's index.json,
// and the first page is the language's own.
fn name_of(file: &str) -> String {
    let name = file.strip_suffix(".json").unwrap_or(file);
    if name == "index" {
        return String::new();
    }
    name.strip_suffix("/index").unwrap_or(name).to_owned()
}
