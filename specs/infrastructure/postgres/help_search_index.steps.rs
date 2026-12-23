//! The steps of `postgres/help_search_index.feature`, carried out against the index kept in the
//! scenario's own database, made by the application's making of it from pages the scenario writes.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (AI.md section 1).
use crate::database;

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::help::make_help_search_index::make_help_search_index;
use croquetscores_application::ports::help_search_index::{
    HelpPageToSearch, HelpPagesToSearch, HelpSearchIndex, HelpSearchResult, SNIPPET_END,
    SNIPPET_START,
};
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::keys::sha256_help_fingerprinter::Sha256HelpFingerprinter;
use croquetscores_infrastructure::postgres::help_search_index::PostgresHelpSearchIndex;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Help {
    database: Option<database::ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    /// The pages of the built help, as the scenario has written them.
    pages: Vec<HelpPageToSearch>,
    unreadable: bool,
    /// Whether the pages are listed from the last to the first.
    backwards: bool,
    /// The code the last making was refused with, or what went wrong where it was not a refusal.
    failure: Option<String>,
    made_again: Option<bool>,
    results: Option<Vec<HelpSearchResult>>,
}

/// The tag and the rules of a language, by the name of its folder of the help. Only the languages
/// the scenarios write in, as the site's list of its languages says of them.
///
/// # Panics
///
/// Where `folder` is not one of the languages the scenarios write in.
fn language_of(folder: &str) -> (&'static str, &'static str) {
    match folder {
        "english" => ("en", "english"),
        "german" => ("de", "german"),
        // Postgres has no rules for Welsh, so it is searched as written.
        "welsh" => ("cy", "simple"),
        _ => panic!("There is no language called {folder}."),
    }
}

/// The built help as the scenario has said it is: its pages, or that it cannot be read.
struct Built(Option<Vec<HelpPageToSearch>>);

#[async_trait]
impl HelpPagesToSearch for Built {
    async fn all(&self) -> Result<Vec<HelpPageToSearch>, Failure> {
        self.0
            .clone()
            .ok_or_else(|| "The help cannot be read.".into())
    }
}

impl Help {
    /// The unit of work the index is kept through.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is an index of the help.
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(
            self.unit_of_work
                .as_ref()
                .expect("There is no index of the help."),
        )
    }

    /// The index of the help, kept in the scenario's database.
    ///
    /// # Panics
    ///
    /// As `unit_of_work` does: where the scenario has not yet said there is an index of the help.
    fn index(&self) -> PostgresHelpSearchIndex {
        PostgresHelpSearchIndex::new(self.unit_of_work())
    }

    /// Keeps `page`: a page written again under the name it had is the page changed, not a second
    /// page.
    fn keep(&mut self, page: HelpPageToSearch) {
        match self
            .pages
            .iter_mut()
            .find(|kept| kept.tag == page.tag && kept.name == page.name)
        {
            Some(kept) => *kept = page,
            None => self.pages.push(page),
        }
    }

    /// Keeps a page of the help written in the language of `folder`, in place of one of the same
    /// name.
    ///
    /// # Panics
    ///
    /// As `language_of` does: where `folder` is not one of the languages the scenarios write in.
    fn write(&mut self, folder: &str, name: &str, title: &str, headings: &[&str], text: &str) {
        let (tag, rules) = language_of(folder);
        self.keep(HelpPageToSearch {
            tag: tag.to_owned(),
            rules: rules.to_owned(),
            name: name.to_owned(),
            title: title.to_owned(),
            headings: headings.iter().map(|&each| each.to_owned()).collect(),
            text: text.to_owned(),
        });
    }

    /// What a restore, a truncate, or a hand in the database does to the pages kept.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is an index of the help, or the database does not
    /// take `sql`.
    async fn lose(&self, sql: &'static str, name: Option<String>) {
        let unit_of_work = self.unit_of_work();
        unit_of_work
            .in_transaction(|| async {
                let mut query = sqlx::query(sql);
                if let Some(name) = name {
                    query = query.bind(name);
                }
                query.execute(unit_of_work.connection()?.get()).await?;
                Ok(())
            })
            .await
            .expect("the pages lost");
    }

    /// What the last search found.
    ///
    /// # Panics
    ///
    /// Where nothing has been searched for yet.
    fn results(&self) -> &[HelpSearchResult] {
        self.results.as_deref().expect("Nothing was searched for.")
    }

    /// The result at `at`, counting from nought.
    ///
    /// # Panics
    ///
    /// Where nothing has been searched for yet, or the search found fewer results than `at` and one
    /// more.
    fn result(&self, at: usize) -> &HelpSearchResult {
        self.results()
            .get(at)
            .unwrap_or_else(|| panic!("There is no result number {}.", at + 1))
    }
}

// The scene -------------------------------------------------------------------

/// Makes the scenario's database, with the index of the help in it.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given(expr = "an index of the help")]
async fn an_index_of_the_help(world: &mut Help) {
    let database = database::ScenarioDatabase::create().await;
    world.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
    world.database = Some(database);
}

/// Writes the page `name` in the language of `folder`, titled `title` and saying `text`.
///
/// # Panics
///
/// Where `folder` is not one of the languages the scenarios write in, as `language_of` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the {word} page {string} titled {string} saying {string}")]
fn a_page(world: &mut Help, folder: String, name: String, title: String, text: String) {
    world.write(&folder, &name, &title, &[], &text);
}

/// Writes the page `name` in the language of `folder`, with one heading.
///
/// # Panics
///
/// Where `folder` is not one of the languages the scenarios write in, as `language_of` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the {word} page {string} titled {string} with the heading {string} saying {string}"
)]
fn a_page_with_a_heading(
    world: &mut Help,
    folder: String,
    name: String,
    title: String,
    heading: String,
    text: String,
) {
    world.write(&folder, &name, &title, &[&heading], &text);
}

/// Writes `count` pages in the language of `folder`, each saying `text`.
///
/// # Panics
///
/// Where `folder` is not one of the languages the scenarios write in, as `language_of` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{int} {word} pages saying {string}")]
fn so_many_pages(world: &mut Help, count: usize, folder: String, text: String) {
    for each in 1..=count {
        world.write(
            &folder,
            &format!("page-{each}"),
            &format!("Page {each}"),
            &[],
            &text,
        );
    }
}

/// Takes the page `name` in the language of `folder` out of the help.
///
/// # Panics
///
/// Where `folder` is not one of the languages the scenarios write in, as `language_of` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the {word} page {string} is no longer in the help")]
fn no_longer_in_the_help(world: &mut Help, folder: String, name: String) {
    let (tag, _) = language_of(&folder);
    world
        .pages
        .retain(|each| !(each.tag == tag && each.name == name));
}

/// Loses every page kept in the index, as a restore might.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help, or the database does not
/// take the deletion.
#[given(expr = "the pages kept are lost")]
async fn the_pages_kept_are_lost(world: &mut Help) {
    world.lose("delete from help_search_pages", None).await;
}

/// Loses the page kept as `name` from the index.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help, or the database does not
/// take the deletion.
#[given(expr = "the page kept as {string} is lost")]
async fn the_page_kept_is_lost(world: &mut Help, name: String) {
    world
        .lose("delete from help_search_pages where name = $1", Some(name))
        .await;
}

#[given(expr = "a help that cannot be read")]
fn a_help_that_cannot_be_read(world: &mut Help) {
    world.unreadable = true;
}

#[given(expr = "the pages are listed the other way round")]
fn listed_the_other_way_round(world: &mut Help) {
    world.backwards = true;
}

#[given(expr = "a help with no pages")]
fn a_help_with_no_pages(world: &mut Help) {
    world.pages.clear();
}

// Making it -------------------------------------------------------------------

impl Help {
    /// Made as a request being served makes it, in a transaction.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is an index of the help.
    async fn make(&self) -> Result<bool, Failure> {
        let mut pages = self.pages.clone();
        if self.backwards {
            pages.reverse();
        }
        let built = Built((!self.unreadable).then_some(pages));
        let index = self.index();
        self.unit_of_work()
            .in_transaction(|| async {
                make_help_search_index(&built, &index, &Sha256HelpFingerprinter).await
            })
            .await
    }
}

/// Makes the index, as the scene the scenario is about, which is to have been made.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help, or the index is not made.
#[given(expr = "the index is made")]
async fn the_index_has_been_made(world: &mut Help) {
    world.make().await.expect("The index was not made.");
}

// A failure is kept for the step that names it, rather than failing the step, so that a scenario
// can be about what the failure left behind. Nothing of an earlier making is kept, so that a step
// about this one is not answered by that one.
/// Makes the index, keeping whether it was made again or what it failed with.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help.
#[when(expr = "the index is made")]
async fn the_index_is_made(world: &mut Help) {
    let made = world.make().await;
    world.made_again = made.as_ref().ok().copied();
    world.failure = made.err().map(|failure| {
        failure
            .downcast_ref::<Refused>()
            .map_or_else(|| failure.to_string(), |refused| refused.code().to_owned())
    });
}

/// Checks the last making failed with `code`.
///
/// # Panics
///
/// Where the last making did not fail, or failed with something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the index is made with the error {string}")]
fn made_with_the_error(world: &mut Help, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}

/// Checks the last making made the index again.
///
/// # Panics
///
/// Where the index was not made, or was made without being made again.
#[then(expr = "the index was made again")]
fn made_again(world: &mut Help) {
    assert_eq!(world.made_again, Some(true), "{:?}", world.failure);
}

/// Checks the last making left the index as it was.
///
/// # Panics
///
/// Where the index was not made, or was made again.
#[then(expr = "the index was not made again")]
fn not_made_again(world: &mut Help) {
    assert_eq!(world.made_again, Some(false), "{:?}", world.failure);
}

/// Checks the fingerprint kept with the index is `fingerprint`.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help, the fingerprint cannot
/// be read, or it is another.
#[then(expr = "the index's fingerprint is {string}")]
async fn the_fingerprint_is(world: &mut Help, fingerprint: String) {
    let index = world.index();
    let kept = world
        .unit_of_work()
        .in_transaction(|| async { index.fingerprint().await })
        .await
        .expect("the fingerprint");
    assert_eq!(kept, Some(fingerprint));
}

// Searching -------------------------------------------------------------------

// Quoted as the site's synonyms quote what it searches for.
/// Searches the index for `searched` in the language of `folder`.
///
/// # Panics
///
/// Where the scenario has not yet said there is an index of the help, `folder` is not one of
/// the languages the scenarios write in, or the search fails.
#[when(expr = "{string} is searched for in {word}")]
async fn searched_for(world: &mut Help, searched: String, folder: String) {
    let (tag, rules) = language_of(&folder);
    let index = world.index();
    let found = world
        .unit_of_work()
        .in_transaction(|| async { index.search(tag, rules, &format!("'{searched}'")).await })
        .await
        .expect("the results");
    world.results = Some(found);
}

// What was found --------------------------------------------------------------

/// Checks the last search found one result.
///
/// # Panics
///
/// Where nothing has been searched for, or the search found another number.
#[then(expr = "there is one result")]
fn one_result(world: &mut Help) {
    assert_eq!(world.results().len(), 1);
}

/// Checks the last search found nothing.
///
/// # Panics
///
/// Where nothing has been searched for, or the search found something.
#[then(expr = "there are no results")]
fn no_results(world: &mut Help) {
    assert_eq!(world.results().len(), 0);
}

/// Checks the last search found `count` results.
///
/// # Panics
///
/// Where nothing has been searched for, or the search found another number.
#[then(expr = "there are {int} results")]
fn so_many_results(world: &mut Help, count: usize) {
    assert_eq!(world.results().len(), count);
}

/// Checks the first result is the page `name`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or it is of
/// another page.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first result is the page {string}")]
fn the_first_is(world: &mut Help, name: String) {
    assert_eq!(world.result(0).name, name);
}

/// Checks the second result is the page `name`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no second result, or it is of
/// another page.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second result is the page {string}")]
fn the_second_is(world: &mut Help, name: String) {
    assert_eq!(world.result(1).name, name);
}

/// Checks the first result is titled `title`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or it has
/// another title.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the title of the first result is {string}")]
fn the_title_of_the_first(world: &mut Help, title: String) {
    assert_eq!(world.result(0).title, title);
}

/// Checks the first result is of the page `name`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or it is of
/// another page.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page of the first result is {string}")]
fn the_page_of_the_first(world: &mut Help, name: String) {
    assert_eq!(world.result(0).name, name);
}

/// Checks the snippet of the first result says `words`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or its
/// snippet does not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the snippet of the first result says {string}")]
fn the_snippet_says(world: &mut Help, words: String) {
    let snippet = &world.result(0).snippet;
    assert!(snippet.contains(&words), "The snippet is {snippet:?}.");
}

/// Checks the snippet of the first result marks `words` as what was found.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or its
/// snippet does not mark `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the snippet of the first result marks {string}")]
fn the_snippet_marks(world: &mut Help, words: String) {
    let snippet = &world.result(0).snippet;
    assert!(
        snippet.contains(&format!("{SNIPPET_START}{words}{SNIPPET_END}")),
        "The snippet is {snippet:?}."
    );
}

/// Checks the score of the first result is more than `least`.
///
/// # Panics
///
/// Where nothing has been searched for, there is no first result, or its
/// score is no more than `least`.
#[then(expr = "the score of the first result is more than {int}")]
fn the_score_is_more_than(world: &mut Help, least: i32) {
    assert!(world.result(0).score > f64::from(least));
}

/// What the runner carries out of these steps: `postgres/help_search_index.feature`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/postgres/help_search_index.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database. A database is dropped once its scenario is
                // over, whether it passed or not.
                let writer = Help::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| world.database.take()) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
