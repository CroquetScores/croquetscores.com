//! A folder holding some pages of the help and pictures for them, written as the build writes
//! them, and a site told to read its help from it, as a site that has the test control may be told
//! (`config.feature`). For scenarios that need a help that has this page in one language and not
//! in another, which the help as it is written cannot give them. The TypeScript harness's was
//! `specs/web/support/helpFolders.ts`.
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Value, json};

use super::site::{random_hex, site_told};
use super::world::WebWorld;

/// A page of the help, in the language with `tag`.
#[derive(Clone, Debug, Default)]
pub struct PageToWrite {
    /// The language it is in.
    pub tag: String,
    /// Its name, which its address ends with.
    pub name: String,
    /// Its title.
    pub title: String,
    /// What the page says, as markup. A picture is `<img src="/help/images/name.png">`.
    pub html: String,
    /// When a page of what's new was released, as "2026-10-13".
    pub released: Option<String>,
}

/// A picture, as the language with `tag` has made it.
#[derive(Clone, Debug, Default)]
pub struct PictureToWrite {
    /// The language that made it.
    pub tag: String,
    /// Its name, which its address ends with.
    pub name: String,
    /// The picture itself.
    pub bytes: Vec<u8>,
}

// The folders made, taken away with the run.
static MADE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Takes away the folders the run made, once its scenarios are over.
pub fn after_all() {
    for folder in MADE.lock().expect("the folders made").drain(..) {
        // A folder already gone is as good as one taken away.
        let _ = std::fs::remove_dir_all(folder);
    }
}

async fn write(file: &Path, content: &[u8]) {
    if let Some(parent) = file.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", parent.display()));
    }
    tokio::fs::write(file, content)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be written: {failure}", file.display()));
}

/// Writes `page` into `folder`, replacing the page of that name if it is there.
///
/// # Panics
///
/// Where the page cannot be written.
pub async fn write_page(folder: &Path, page: &PageToWrite) {
    let mut written = json!({
        "title": page.title,
        "html": page.html,
    });
    if let Some(released) = &page.released {
        written["released"] = Value::from(released.as_str());
    }
    written["headings"] = json!([page.title]);
    written["text"] = Value::from(page.title.as_str());
    write(
        &folder.join(&page.tag).join(format!("{}.json", page.name)),
        written.to_string().as_bytes(),
    )
    .await;
}

// The folder each scenario's site reads its help from, made when it is first asked for, together
// with the site: a site is told where its help is as it is started, and is read afresh with every
// request, so that a page written afterwards is the page the site reads from then on.
struct HelpFolder(PathBuf);

/// The folder the scenario's site reads its help from, made with the site.
///
/// # Panics
///
/// Where the folder cannot be made.
pub async fn help_folder_of(world: &mut WebWorld) -> PathBuf {
    if let Some(HelpFolder(found)) = world.kept::<HelpFolder>() {
        return found.clone();
    }
    let folder = std::env::temp_dir().join(format!("croquet-help-{}", random_hex(6)));
    tokio::fs::create_dir_all(&folder)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", folder.display()));
    MADE.lock().expect("the folders made").push(folder.clone());
    world.keep(HelpFolder(folder.clone()));
    let told = folder.to_str().expect("a folder named in plain text");
    world.base_url = site_told(&[("TEST_HELP_DIRECTORY", told)]).await.base_url;
    folder
}

/// Writes the pages and pictures, and has the scenario talk to a site that reads them.
///
/// # Panics
///
/// Where a page or a picture cannot be written.
pub async fn a_help_holding(
    world: &mut WebWorld,
    pages: &[PageToWrite],
    pictures: &[PictureToWrite],
) {
    let folder = help_folder_of(world).await;
    for page in pages {
        write_page(&folder, page).await;
    }
    for picture in pictures {
        write(
            &folder.join("images").join(&picture.tag).join(&picture.name),
            &picture.bytes,
        )
        .await;
    }
}
