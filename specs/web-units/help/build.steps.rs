//! The steps of `help/build.feature`, carried out against `src/crates/web/src/help/build.rs`, over
//! a folder of each scenario's own that holds the help as it is written, beside where it is built.
//! What was built is read as the site reads it, by `help/library.rs` and `help/pages_to_search.rs`,
//! so that a page written where the site does not look fails here. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use crate::scenario_folders;

use std::fs;
use std::path::{Path, PathBuf};

use croquetscores_application::ports::help_search_index::HelpPagesToSearch;
use croquetscores_web::help::build::{HelpNotBuilt, build_help};
use croquetscores_web::help::library::{HelpLibrary, HelpPage};
use croquetscores_web::help::pages_to_search::help_pages_to_search_in;
use cucumber::{World, given, then, when};
use scenario_folders::an_empty_folder_of_its_own;

/// The help of the scenario's own, as it is written and as it was built.
#[derive(Debug, World)]
#[world(init = Self::new)]
struct Building {
    folder: PathBuf,
    /// What the last build said: how many languages it built, or why it built none.
    outcome: Option<Result<usize, HelpNotBuilt>>,
}

impl Building {
    fn new() -> Self {
        let folder = an_empty_folder_of_its_own("help-build");
        fs::create_dir_all(folder.join("docs").join("help")).expect("the help's folder");
        Self {
            folder,
            outcome: None,
        }
    }

    /// Where the help is written, a folder to each language.
    fn source(&self) -> PathBuf {
        self.folder.join("docs").join("help")
    }

    /// Where the help is built.
    fn built(&self) -> PathBuf {
        self.folder.join("dist").join("help")
    }

    /// Writes `file` of the help written in `language` as `contents`.
    fn write(&self, language: &str, file: &str, contents: &[u8]) {
        let path = self.source().join(language).join(file);
        fs::create_dir_all(path.parent().expect("a file is in a folder")).expect("a folder");
        fs::write(path, contents).expect("a file of the help");
    }

    fn build(&mut self) {
        self.outcome = Some(build_help(&self.source(), &self.built()));
    }

    /// The page called `name` in the language with `tag`, as the site reads it.
    async fn page(&self, tag: &str, name: &str) -> Option<HelpPage> {
        HelpLibrary::in_folder(self.built())
            .page(tag, name)
            .await
            .expect("a page that is there can be read")
    }

    /// What the last build said was wrong with the help.
    ///
    /// # Panics
    ///
    /// Where the help has not been built, or the build did not fail for what was written.
    fn problems(&self) -> &[String] {
        match self.outcome.as_ref().expect("The help was not built.") {
            Err(HelpNotBuilt::Wrong(problems)) => problems,
            other => panic!("The build did not find the help wrong: {other:?}"),
        }
    }
}

/// A page with nothing in it but a heading, so that it is called by it.
fn called(title: &str) -> Vec<u8> {
    format!("# {title}\n").into_bytes()
}

/// What a picture is written as, the language that made it, so that whose picture was built is
/// told by what it says.
fn picture_of(language: &str) -> Vec<u8> {
    format!("a picture made in {language}").into_bytes()
}

// The help as it is written ---------------------------------------------------------------------

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} page {string} called {string}")]
fn the_help_has_the_page_called(
    help: &mut Building,
    language: String,
    file: String,
    title: String,
) {
    help.write(&language, &file, &called(&title));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} page {string} released on {string}")]
fn the_help_has_the_page_released_on(
    help: &mut Building,
    language: String,
    file: String,
    date: String,
) {
    help.write(
        &language,
        &file,
        format!("# What's new\n\n## Released {date}\n").as_bytes(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} page {string} saying {string}")]
fn the_help_has_the_page_saying(
    help: &mut Building,
    language: String,
    file: String,
    words: String,
) {
    help.write(&language, &file, words.as_bytes());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} page {string} linking to {string}")]
fn the_help_has_the_page_linking_to(
    help: &mut Building,
    language: String,
    file: String,
    target: String,
) {
    help.write(
        &language,
        &file,
        format!("# Help\n\n[A page]({target})\n").as_bytes(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} page {string} showing {string}")]
fn the_help_has_the_page_showing(
    help: &mut Building,
    language: String,
    file: String,
    picture: String,
) {
    help.write(
        &language,
        &file,
        format!("# Help\n\n![A picture]({picture})\n").as_bytes(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help has the {string} picture {string}")]
fn the_help_has_the_picture(help: &mut Building, language: String, file: String) {
    help.write(&language, &file, &picture_of(&language));
}

/// Writes `words` at the end of a page already written.
///
/// # Panics
///
/// Where the page was not written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the {string} page {string} also says {string}")]
fn the_page_also_says(help: &mut Building, language: String, file: String, words: String) {
    let path = help.source().join(language).join(file);
    let mut written = fs::read_to_string(&path).expect("the page was written");
    written.push('\n');
    written.push_str(&words);
    written.push('\n');
    fs::write(path, written).expect("the page");
}

/// Writes the page and builds the help with it.
///
/// # Panics
///
/// Where that build fails.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the help was built with the {string} page {string} called {string}")]
fn the_help_was_built_with_the_page_called(
    help: &mut Building,
    language: String,
    file: String,
    title: String,
) {
    help.write(&language, &file, &called(&title));
    help.build();
    if let Some(Err(failure)) = &help.outcome {
        panic!("The help could not be built: {failure}");
    }
}

#[given(expr = "the {string} page {string} is taken out of the help")]
fn the_page_is_taken_out_of_the_help(help: &mut Building, language: String, file: String) {
    fs::remove_file(help.source().join(language).join(file)).expect("the page was there");
}

// Building it -----------------------------------------------------------------------------------

#[when(expr = "the help is built")]
fn the_help_is_built(help: &mut Building) {
    help.build();
}

// What was built --------------------------------------------------------------------------------

/// Checks that the build worked.
///
/// # Panics
///
/// Where it failed, or the help was not built.
#[then(expr = "the build works")]
fn the_build_works(help: &mut Building) {
    match help.outcome.as_ref().expect("The help was not built.") {
        Ok(_) => {}
        Err(failure) => panic!("The build failed: {failure}"),
    }
}

/// Checks that the build failed.
///
/// # Panics
///
/// Where it worked, or the help was not built.
#[then(expr = "the build fails")]
fn the_build_fails(help: &mut Building) {
    let outcome = help.outcome.as_ref().expect("The help was not built.");
    assert!(outcome.is_err(), "The build worked: {outcome:?}");
}

/// Checks that the build failed, and said `problem` of what is wrong with the help.
///
/// # Panics
///
/// Where it did not say it, or worked, or the help was not built.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the build fails saying {string}")]
fn the_build_fails_saying(help: &mut Building, problem: String) {
    // Cucumber leaves a quotation mark written in a step escaped.
    let problem = problem.replace("\\\"", "\"");
    let problems = help.problems();
    assert!(problems.contains(&problem), "{problems:#?}");
}

/// Checks the title of the page the site reads as `name` in the language with `tag`.
///
/// # Panics
///
/// Where the site reads no such page, or one called something else.
#[then(expr = "the built help has the {string} page {string} called {string}")]
async fn the_built_help_has_the_page_called(
    help: &mut Building,
    tag: String,
    name: String,
    title: String,
) {
    let page = help
        .page(&tag, &name)
        .await
        .unwrap_or_else(|| panic!("The built help has no {tag} page {name}."));
    assert_eq!(page.title, title);
}

/// Checks that the site reads no page as `name` in the language with `tag`.
///
/// # Panics
///
/// Where it reads one.
#[then(expr = "the built help has no {string} page {string}")]
async fn the_built_help_has_no_page(help: &mut Building, tag: String, name: String) {
    let page = help.page(&tag, &name).await;
    assert_eq!(page, None);
}

/// Checks the date the site reads the page `name` in the language with `tag` as released on.
///
/// # Panics
///
/// Where the site reads no such page, or one that says another date or none.
#[then(expr = "the built {string} page {string} says it was released on {string}")]
async fn the_built_page_says_it_was_released_on(
    help: &mut Building,
    tag: String,
    name: String,
    date: String,
) {
    let page = help
        .page(&tag, &name)
        .await
        .unwrap_or_else(|| panic!("The built help has no {tag} page {name}."));
    assert_eq!(page.released, Some(date));
}

/// Checks that the search of the help would find `word` in the page `name` in the language with
/// `tag`, as it reads the built help.
///
/// # Panics
///
/// Where the search lists no such page, or one that does not say `word`.
#[then(expr = "the built {string} page {string} can be searched for {string}")]
async fn the_built_page_can_be_searched_for(
    help: &mut Building,
    tag: String,
    name: String,
    word: String,
) {
    let tags = vec![tag.clone()];
    let listed = help_pages_to_search_in(help.built(), move || tags.clone())
        .all()
        .await
        .expect("the built help can be read");
    let page = listed
        .iter()
        .find(|page| page.tag == tag && page.name == name)
        .unwrap_or_else(|| panic!("The search lists no {tag} page {name}: {listed:?}"));
    assert!(page.text.contains(&word), "{:?}", page.text);
}

/// Checks that the language with `tag` has the picture `name`, and that it is the one that
/// language made.
///
/// # Panics
///
/// Where the site reads no such picture, or another language's.
#[then(expr = "the built help has the {string} picture {string}")]
async fn the_built_help_has_the_picture(help: &mut Building, tag: String, name: String) {
    let picture = HelpLibrary::in_folder(help.built())
        .image(&tag, &name)
        .await
        .expect("a picture that is there can be read")
        .unwrap_or_else(|| panic!("The built help has no {tag} picture {name}."));
    let language = language_of_tag(&tag);
    assert_eq!(picture, picture_of(language));
}

/// The folder of the help a tag of the scenarios' is written in.
fn language_of_tag(tag: &str) -> &'static str {
    match tag {
        "en" => "english",
        "cy" => "welsh",
        other => panic!("No scenario writes pictures in {other}."),
    }
}

/// Takes the scenario's folder away.
fn tidy(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
}

/// What the runner carries out of these steps: `help/build.feature`, on a runtime of its own.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with("specs/web-units/help/build.feature", |features, filter| {
        // On a runtime of tokio's, which what reads the built help is. Run to the end and say what
        // happened, and fail when a step has no definition, since a scenario that quietly did
        // nothing would read as one that passed. Each scenario's folder is taken away once it has
        // run.
        let writer = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime")
            .block_on(
                Building::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .after(|_, _, _, _, help| {
                        Box::pin(async move {
                            if let Some(help) = help {
                                tidy(&help.folder);
                            }
                        })
                    })
                    .filter_run(features, filter),
            );
        !cucumber::writer::Stats::execution_has_failed(&writer)
    })
}
