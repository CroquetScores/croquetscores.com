//! The help as the site reads it: the pages of every language that scripts/build-help.mjs wrote,
//! read from disk when one is asked for, as `helpLibrary.ts` reads them for the TypeScript site
//! (`help_library.feature`). The help is rarely read and there are a few hundred pages, so keeping
//! them in memory would cost every site time to start and room to run for the sake of a few
//! milliseconds on a page few readers open.
//!
//! The build writes a page "a/b" as a/b.json, and the page of a folder "a" as a/index.json, which
//! is how they sit among the files they were written from. A site that has not been built has no
//! help, and says so with pages that are not there rather than failing, since nothing else on it
//! needs the help.
//!
//! The pictures are read here too, from the folder of each language's beneath images/, which is
//! where the build puts them, the screenshots showing the site in that language.
//!
//! Of each page what a page of the help is drawn with is read, its title and its markup, and when a
//! page of what's new says it was released, which the alert announcing it goes by (`whats_new.rs`).

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

// The folder beneath the help that the build puts the pictures in.
const IMAGES_FOLDER: &str = "images";

/// A page of the help, as the build wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpPage {
    /// What the page is called, which is its first heading.
    pub title: String,
    /// The page, as markup.
    pub html: String,
    /// When a page of what's new says it was released, as "2026-10-13", where it says.
    pub released: Option<String>,
}

/// The help the build wrote under a folder.
#[derive(Debug, Clone)]
pub struct HelpLibrary {
    folder: PathBuf,
}

impl HelpLibrary {
    /// The help the build wrote under `folder`.
    #[must_use]
    pub fn in_folder(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The page called `name` in the language with `tag`, where it has been written. The first
    /// page of the help is called nothing.
    ///
    /// # Errors
    ///
    /// Where the page is there and cannot be read, or what is read is not a page: that is a fault
    /// of the build or of the disk, and not a page that was never written.
    pub async fn page(&self, tag: &str, name: &str) -> std::io::Result<Option<HelpPage>> {
        // The file's own name is not an address: the page of a folder is the folder's, so that a
        // page has one address and not two.
        if name == "index" || name.ends_with("/index") {
            return Ok(None);
        }
        let found = if name.is_empty() {
            self.read_in(&[tag, "index.json"]).await?
        } else {
            match self.read_in(&[tag, &format!("{name}.json")]).await? {
                Some(found) => Some(found),
                None => self.read_in(&[tag, name, "index.json"]).await?,
            }
        };
        found.map(|found| page_of(&found)).transpose()
    }

    /// The picture called `name` as the language with `tag` made it, where it has made one: the
    /// screenshots show the site in that language.
    ///
    /// # Errors
    ///
    /// Where the picture is there and cannot be read, which is a fault of the disk.
    pub async fn image(&self, tag: &str, name: &str) -> std::io::Result<Option<Vec<u8>>> {
        self.read_in(&[IMAGES_FOLDER, tag, name]).await
    }

    // The file at `parts` beneath the folder, where there is one. The parts come from an address
    // a reader typed, so one that would climb out of the folder, or hold a character no file's
    // name can, is refused here rather than trusted to the route.
    async fn read_in(&self, parts: &[&str]) -> std::io::Result<Option<Vec<u8>>> {
        if parts.iter().any(|part| part.contains('\0')) {
            return Ok(None);
        }
        let Some(file) = resolved_beneath(&self.folder, parts) else {
            return Ok(None);
        };
        match tokio::fs::read(&file).await {
            Ok(found) => Ok(Some(found)),
            // What a file that is not there looks like, a name that is a folder included: each
            // is an answer of "there is no such page", and not a fault.
            Err(failure)
                if matches!(
                    failure.kind(),
                    ErrorKind::NotFound | ErrorKind::IsADirectory | ErrorKind::NotADirectory
                ) =>
            {
                Ok(None)
            }
            Err(failure) => Err(failure),
        }
    }
}

// The file `parts` name beneath `folder`, with their dots taken out as `resolve` takes them out
// for the TypeScript site: from the parts as written and not from the disk, so that what is
// judged is what was asked for, and a folder that is not there can be climbed back out of as it
// can there. Nothing where what is left is not beneath the folder.
fn resolved_beneath(folder: &Path, parts: &[&str]) -> Option<PathBuf> {
    let mut beneath: Vec<&OsStr> = Vec::new();
    for part in parts {
        for component in Path::new(part).components() {
            match component {
                Component::Normal(named) => beneath.push(named),
                Component::CurDir => {}
                Component::ParentDir => {
                    beneath.pop()?;
                }
                // A part that begins at the root, or names a drive, is somewhere else entirely.
                Component::RootDir | Component::Prefix(_) => return None,
            }
        }
    }
    if beneath.is_empty() {
        return None;
    }
    let mut file = folder.to_path_buf();
    file.extend(beneath);
    Some(file)
}

fn page_of(found: &[u8]) -> std::io::Result<HelpPage> {
    let read: Value = serde_json::from_slice(found)?;
    let text = |field: &str| {
        read.get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                std::io::Error::new(
                    ErrorKind::InvalidData,
                    format!("A page of the help has no {field}."),
                )
            })
    };
    Ok(HelpPage {
        title: text("title")?,
        html: text("html")?,
        released: read
            .get("released")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}
