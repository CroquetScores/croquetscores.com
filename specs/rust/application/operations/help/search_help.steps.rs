//! The steps of `search_help.feature`, carried out against
//! `rust/crates/application/src/operations/help/search_help.rs`, through a mediator with the
//! handler registered on it, over a stand-in for the index. The port's site does not search the
//! help yet, so nothing else registers it. What was answered, or what asking failed with, is kept
//! for the scenario. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::fmt;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::help_search_index::{
    HelpPageToSearch, HelpSearchIndex, HelpSearchResult,
};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::help::search_help::{SearchHelp, SearchHelpHandler};
use cucumber::{World, given, then, when};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Searched {
    tag: String,
    rules: String,
    query: String,
}

/// What the stand-in fails with, recognised by being this and not by what it says.
#[derive(Debug)]
struct IndexFailed;

impl fmt::Display for IndexFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The index could not be searched.")
    }
}

impl std::error::Error for IndexFailed {}

#[derive(Debug, Default)]
struct Held {
    searched: Vec<Searched>,
    found: Vec<HelpSearchResult>,
    fails: bool,
}

/// Keeps what it was asked, and answers with the pages it was given, in the order it was given
/// them, whatever it was asked: which pages match is the real index's to say, and saying it again
/// here would be a second index.
#[derive(Debug, Default)]
struct StandInIndex(Mutex<Held>);

impl StandInIndex {
    /// What the stand-in holds, locked.
    ///
    /// # Panics
    ///
    /// Where the lock on what it holds has been poisoned by a panic while it was held.
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.0.lock().expect("the stand-in's lock")
    }
}

#[async_trait]
impl HelpSearchIndex for StandInIndex {
    async fn fingerprint(&self) -> Result<Option<String>, Failure> {
        Ok(None)
    }

    /// Never made here: searching is all these scenarios ask of it.
    async fn replace(
        &self,
        _pages: &[HelpPageToSearch],
        _fingerprint: &str,
    ) -> Result<(), Failure> {
        Ok(())
    }

    /// Keeps what it was asked, and answers with the pages it was told it finds, or fails where it
    /// was told it cannot be searched.
    ///
    /// # Panics
    ///
    /// Where the lock on what it holds has been poisoned by a panic while it was held.
    async fn search(
        &self,
        tag: &str,
        rules: &str,
        query: &str,
    ) -> Result<Vec<HelpSearchResult>, Failure> {
        let mut held = self.held();
        held.searched.push(Searched {
            tag: tag.to_owned(),
            rules: rules.to_owned(),
            query: query.to_owned(),
        });
        if held.fails {
            return Err(Box::new(IndexFailed));
        }
        Ok(held.found.clone())
    }
}

#[derive(Debug, Default, World)]
struct SearchingHelp {
    index: Option<Arc<StandInIndex>>,
    answered: Option<Result<Vec<HelpSearchResult>, Failure>>,
}

impl SearchingHelp {
    /// The stand-in for the index.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is a stand-in for the index.
    fn index(&self) -> &Arc<StandInIndex> {
        self.index
            .as_ref()
            .expect("There is no stand-in for the index.")
    }

    /// The page the index was told it finds by `name`, which must be one: a name mistyped in a
    /// scenario would otherwise change nothing and pass.
    ///
    /// # Panics
    ///
    /// Where the index was not told it finds a page called `name`, there is no stand-in for the
    /// index yet, or the lock on what the stand-in holds has been poisoned.
    fn change_page(&self, name: &str, change: impl FnOnce(&mut HelpSearchResult)) {
        let mut held = self.index().held();
        let page = held
            .found
            .iter_mut()
            .find(|page| page.name == name)
            .unwrap_or_else(|| panic!("The index was not told it finds {name}."));
        change(page);
    }

    /// The one search the scenario asked for: a scenario that asks about it means the only one, and
    /// a second would be something else to look at.
    ///
    /// # Panics
    ///
    /// Where the index was searched other than once, there is no stand-in for the index, or the
    /// lock on what the stand-in holds has been poisoned.
    fn only_search(&self) -> Searched {
        let held = self.index().held();
        assert_eq!(held.searched.len(), 1, "The index was not searched once.");
        held.searched[0].clone()
    }

    /// The pages searching the help answered.
    ///
    /// # Panics
    ///
    /// Where the help has not been searched yet, or searching it failed.
    fn pages_answered(&self) -> &[HelpSearchResult] {
        match self
            .answered
            .as_ref()
            .expect("The help has not been searched.")
        {
            Ok(pages) => pages,
            Err(failure) => panic!("Searching the help failed: {failure:?}."),
        }
    }

    /// The page answered at the place `ordinal` names: first, second or third.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is not first, second or third, fewer pages were answered than that, or the
    /// help has not been searched yet or searching it failed.
    fn page_answered(&self, ordinal: &str) -> &HelpSearchResult {
        let place = ["first", "second", "third"]
            .iter()
            .position(|each| *each == ordinal)
            .unwrap_or_else(|| panic!("{ordinal} is no place in a list."));
        self.pages_answered()
            .get(place)
            .unwrap_or_else(|| panic!("No {ordinal} page was answered."))
    }
}

// The index --------------------------------------------------------------------------------------

/// Stands in for the index of the help.
#[given("a stand-in for the index of the help")]
fn a_stand_in(world: &mut SearchingHelp) {
    world.index = Some(Arc::new(StandInIndex::default()));
}

// Found with a title, a score and a snippet of its own, so that a scenario that says nothing of
// them still has a page the reader could be shown.
/// Tells the stand-in it finds the page called `name`.
///
/// # Panics
///
/// Where there is no stand-in for the index yet, or the lock on what it holds has been poisoned.
#[given(expr = "the index finds the page {string}")]
fn finds_the_page(world: &mut SearchingHelp, name: String) {
    world.index().held().found.push(HelpSearchResult {
        title: format!("The page {name}"),
        score: 0.5,
        snippet: format!("Something of the page {name}."),
        name,
    });
}

/// Gives the page called `name` the title it is found with.
///
/// # Panics
///
/// Where the index was not told it finds a page called `name`, there is no stand-in for it, or the
/// lock on what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the page {string} is titled {string}")]
fn titled(world: &mut SearchingHelp, name: String, title: String) {
    world.change_page(&name, |page| page.title = title);
}

/// Gives the page called `name` the score it is found with.
///
/// # Panics
///
/// Where the index was not told it finds a page called `name`, there is no stand-in for it, or the
/// lock on what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the page {string} was found with the score {float}")]
fn scored(world: &mut SearchingHelp, name: String, score: f64) {
    world.change_page(&name, |page| page.score = score);
}

/// Gives the page called `name` the snippet it is found with.
///
/// # Panics
///
/// Where the index was not told it finds a page called `name`, there is no stand-in for it, or the
/// lock on what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the page {string} was found with the snippet {string}")]
fn with_snippet(world: &mut SearchingHelp, name: String, snippet: String) {
    world.change_page(&name, |page| page.snippet = snippet);
}

/// Has the stand-in fail when it is searched.
///
/// # Panics
///
/// Where there is no stand-in for the index yet, or the lock on what it holds has been poisoned.
#[given("the index cannot be searched")]
fn cannot_be_searched(world: &mut SearchingHelp) {
    world.index().held().fails = true;
}

// Searching ---------------------------------------------------------------------------------------

/// Searches the help through a mediator with the handler registered on it, over the stand-in.
///
/// # Panics
///
/// Where there is no stand-in for the index yet, the handler cannot be registered, or the lock on
/// what the stand-in holds has been poisoned, so that searching it panics.
#[when(expr = "the help is searched in {string} by the rules {string} for {string}")]
async fn searched(world: &mut SearchingHelp, tag: String, rules: String, query: String) {
    let mut mediator = Mediator::default();
    mediator
        .handle_query(SearchHelpHandler::new(
            Arc::clone(world.index()) as Arc<dyn HelpSearchIndex>
        ))
        .expect("the handler is registered");
    world.answered = Some(mediator.query(SearchHelp { tag, rules, query }).await);
}

// What the index was asked -----------------------------------------------------------------------

/// Checks the index was searched in `tag`.
///
/// # Panics
///
/// Where it was searched in another, or other than once, there is no stand-in for it, or the lock
/// on what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the index was searched in {string}")]
fn searched_in(world: &mut SearchingHelp, tag: String) {
    assert_eq!(world.only_search().tag, tag);
}

/// Checks the index was searched by `rules`.
///
/// # Panics
///
/// Where it was searched by others, or other than once, there is no stand-in for it, or the lock on
/// what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the index was searched by the rules {string}")]
fn searched_by(world: &mut SearchingHelp, rules: String) {
    assert_eq!(world.only_search().rules, rules);
}

/// Checks the index was searched for `query`.
///
/// # Panics
///
/// Where it was searched for something else, or other than once, there is no stand-in for it, or
/// the lock on what the stand-in holds has been poisoned.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the index was searched for {string}")]
fn searched_for(world: &mut SearchingHelp, query: String) {
    assert_eq!(world.only_search().query, query);
}

/// Checks the index was searched once.
///
/// # Panics
///
/// Where it was searched other than once, there is no stand-in for it, or the lock on what
/// the stand-in holds has been poisoned.
#[then("the index was searched once")]
fn searched_once(world: &mut SearchingHelp) {
    assert_eq!(world.index().held().searched.len(), 1);
}

// What was answered -------------------------------------------------------------------------------

/// Checks no page was answered.
///
/// # Panics
///
/// Where any page was, or the help has not been searched yet, or searching it failed.
#[then("no page is answered")]
fn none_answered(world: &mut SearchingHelp) {
    assert_eq!(world.pages_answered().len(), 0);
}

/// Checks `count` pages were answered.
///
/// # Panics
///
/// Where another number were, or the help has not been searched yet, or searching it failed.
#[then(expr = "{int} pages are answered")]
fn count_answered(world: &mut SearchingHelp, count: usize) {
    assert_eq!(world.pages_answered().len(), count);
}

/// Checks the page answered at the place `ordinal` names is the one called `name`.
///
/// # Panics
///
/// Where it is another, or none was answered there, or the help has not been searched yet, or
/// searching it failed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second|third) page answered is "([^"]*)"$"#)]
fn the_page_answered_is(world: &mut SearchingHelp, ordinal: String, name: String) {
    assert_eq!(world.page_answered(&ordinal).name, name);
}

/// Checks the title of the first page answered.
///
/// # Panics
///
/// Where it is another, or no page was answered, or the help has not been searched yet, or
/// searching it failed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the title of the first page answered is {string}")]
fn title_answered(world: &mut SearchingHelp, title: String) {
    assert_eq!(world.page_answered("first").title, title);
}

/// Checks the score of the first page answered.
///
/// # Panics
///
/// Where it is another, or no page was answered, or the help has not been searched yet, or
/// searching it failed.
#[then(expr = "the score of the first page answered is {float}")]
#[allow(clippy::float_cmp)] // The score is handed on, not worked out, so it is the same number.
fn score_answered(world: &mut SearchingHelp, score: f64) {
    assert_eq!(world.page_answered("first").score, score);
}

/// Checks the snippet of the first page answered.
///
/// # Panics
///
/// Where it is another, or no page was answered, or the help has not been searched yet, or
/// searching it failed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the snippet of the first page answered is {string}")]
fn snippet_answered(world: &mut SearchingHelp, snippet: String) {
    assert_eq!(world.page_answered("first").snippet, snippet);
}

/// Checks searching the help failed with the stand-in's own failure, handed on unchanged.
///
/// # Panics
///
/// Where it answered pages, or failed with anything else, or the help has not been searched yet.
#[then("searching the help failed as the index did")]
fn failed_as_the_index_did(world: &mut SearchingHelp) {
    match world
        .answered
        .as_ref()
        .expect("The help has not been searched.")
    {
        Ok(pages) => panic!("Expected a failure, and {pages:?} was answered."),
        Err(failure) => assert!(
            failure.downcast_ref::<IndexFailed>().is_some(),
            "Expected the index's failure, and got {failure:?}."
        ),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        SearchingHelp::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/application/operations/help/search_help.feature"
            )),
    );
}
