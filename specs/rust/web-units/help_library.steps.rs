// The steps of help_library.feature, carried out against rust/crates/web/src/help_library.rs, over
// a folder of pages and pictures written for each scenario as the build writes them. Not a harness of cargo's:
// cucumber reads the feature and calls these, and there are no tests besides (AI.md section 1).
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};

use croquetscores_web::help_library::{HelpLibrary, HelpPage};
use cucumber::{World, given, then, when};
use serde_json::json;

static SCENARIOS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, World)]
#[world(init = Self::new)]
struct Built {
    // Where this scenario's files are: the built help beneath it, in help/, and anything that is
    // not the help beside that.
    folder: PathBuf,
    never_built: bool,
    read: Option<Option<HelpPage>>,
    picture_read: Option<Option<Vec<u8>>>,
}

impl Built {
    fn new() -> Self {
        Self {
            folder: std::env::temp_dir().join(format!(
                "help-library-{}-{}",
                process::id(),
                SCENARIOS.fetch_add(1, Ordering::Relaxed)
            )),
            never_built: false,
            read: None,
            picture_read: None,
        }
    }

    fn help(&self) -> PathBuf {
        self.folder.join("help")
    }

    // The help as the site is told where it is: a folder that is not there, where it was never
    // built.
    fn library(&self) -> HelpLibrary {
        HelpLibrary::in_folder(if self.never_built {
            self.folder.join("not-built")
        } else {
            self.help()
        })
    }

    fn page_read(&self) -> Option<&HelpPage> {
        self.read
            .as_ref()
            .expect("No page was asked to be read.")
            .as_ref()
    }
}

fn write(file: &PathBuf, content: &str) {
    fs::create_dir_all(file.parent().expect("A file is written in a folder."))
        .expect("The folder of a file could be made.");
    fs::write(file, content).expect("A file could be written.");
}

#[given(expr = "the built help has the {string} page {string} called {string}")]
fn the_built_help_has(built: &mut Built, tag: String, name: String, title: String) {
    let page = json!({ "title": title, "html": format!("<h1>{title}</h1>") });
    write(
        &built.help().join(tag).join(format!("{name}.json")),
        &page.to_string(),
    );
}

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

#[given(expr = "a file {string} beside the built help")]
fn a_file_beside_the_built_help(built: &mut Built, name: String) {
    let page = json!({ "title": "Secret", "html": "<h1>Secret</h1>" });
    write(&built.folder.join(name), &page.to_string());
}

#[given("the help was never built")]
fn the_help_was_never_built(built: &mut Built) {
    built.never_built = true;
}

#[when(expr = "the {string} page {string} is read")]
async fn the_page_is_read(built: &mut Built, tag: String, name: String) {
    let read = built
        .library()
        .page(&tag, &name)
        .await
        .expect("The page could be read, or was not there.");
    built.read = Some(read);
}

#[then(expr = "the page read is called {string}")]
fn the_page_read_is_called(built: &mut Built, title: String) {
    assert_eq!(
        built.page_read().map(|page| page.title.as_str()),
        Some(title.as_str())
    );
}

#[then(expr = "the page read says it was released on {string}")]
fn the_page_read_says_it_was_released(built: &mut Built, released: String) {
    assert_eq!(
        built.page_read().and_then(|page| page.released.as_deref()),
        Some(released.as_str())
    );
}

#[then("the page read does not say when it was released")]
fn the_page_read_does_not_say_when(built: &mut Built) {
    let page = built.page_read().expect("A page was read.");
    assert_eq!(page.released, None);
}

#[then("no page is read")]
fn no_page_is_read(built: &mut Built) {
    assert_eq!(built.page_read(), None);
}

// A picture of each language says which it is, so that one language's is told from another's.
fn picture_of(tag: &str) -> Vec<u8> {
    format!("the {tag} picture").into_bytes()
}

#[given(expr = "the built help has the {string} picture {string}")]
fn the_built_help_has_the_picture(built: &mut Built, tag: String, name: String) {
    let file = built.help().join("images").join(&tag).join(name);
    fs::create_dir_all(file.parent().expect("A picture is in a folder."))
        .expect("The folder of a picture could be made.");
    fs::write(&file, picture_of(&tag)).expect("A picture could be written.");
}

#[when(expr = "the {string} picture {string} is read")]
async fn the_picture_is_read(built: &mut Built, tag: String, name: String) {
    let read = built
        .library()
        .image(&tag, &name)
        .await
        .expect("The picture could be read, or was not there.");
    built.picture_read = Some(read);
}

fn picture_read(built: &Built) -> Option<&Vec<u8>> {
    built
        .picture_read
        .as_ref()
        .expect("No picture was asked to be read.")
        .as_ref()
}

#[then(expr = "the picture read is the {string} one")]
fn the_picture_read_is(built: &mut Built, tag: String) {
    assert_eq!(picture_read(built), Some(&picture_of(&tag)));
}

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
