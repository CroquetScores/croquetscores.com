//! The steps of asking for the archived tournaments for an app, over the world of the application's
//! features about accounts and tournaments: askings sent through the mediator the application's
//! tournaments are stood up in, with nobody signed in, and the tournaments the page answered, found
//! by the names the scenario gave them. What the page says besides its tournaments is said in the
//! steps of a year's tournaments for an app
//! (`support/tournaments/for_apps/listing_tournaments_for_apps.rs`), since the two are answered in
//! the same terms, and the size of a page asked for here is kept where those keep theirs. Included
//! by the steps of asking for the archived tournaments.
use croquetscores_application::operations::tournaments::itself::tournaments_archived::{
    TournamentArchived, TournamentsArchived,
};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Asks for page `page` of the archived tournaments of `website`, and keeps what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_the_archived_tournaments(&mut self, website: &str, page: f64) {
        let outcome = self
            .mediator()
            .query(TournamentsArchived {
                website: website.to_owned(),
                archived_since: self.tournaments.archived_since_asked,
                page,
                // A page of 100 where the scenario says nothing, as the feature says, and not the
                // handler's most: the feature is what the scenarios are held to.
                page_size: self.tournaments.page_size_asked.unwrap_or(100.0),
            })
            .await;
        self.tournaments.page_archived = self.answered_or_refused(outcome);
        self.tournaments.page_for_apps = None;
        self.tournaments.page_changed_year = None;
        self.tournaments.listed_of_website = None;
    }

    /// The archived tournaments the page answered.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the archived tournaments not having been asked for or the asking
    /// having been refused.
    fn the_archived_answered(&self) -> &[TournamentArchived] {
        &self
            .tournaments
            .page_archived
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
            .tournaments
    }

    /// The archived tournaments answered that are the one the scenario created as `name`.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, nothing was answered, the archived
    /// tournaments not having been asked for or the asking having been refused.
    fn the_archived_called(&self, name: &str) -> Vec<&TournamentArchived> {
        let id = self.tournament_named(name);
        self.the_archived_answered()
            .iter()
            .filter(|each| each.tournament_id == id.value())
            .collect()
    }
}

/// Notes that only the tournaments archived since `written` are to be asked for.
///
/// # Panics
///
/// Where `written` is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "only the tournaments archived since {string} are to be asked for")]
fn archived_since(world: &mut Accounts, written: String) {
    world.tournaments.archived_since_asked = Some(moment(&written));
}

// Any number is a size for this step, so that one that cannot be asked for can be asked for and
// refused.
/// Notes the size of the pages of archived tournaments to be asked for.
#[given(regex = r"^pages of (-?[\d.]+) archived tournaments? are to be asked for$")]
fn pages_of(world: &mut Accounts, size: f64) {
    world.tournaments.page_size_asked = Some(size);
}

/// Asks for the first page of the archived tournaments of croquetscores.com.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_archived_tournaments` says.
#[when(expr = "the archived tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world
        .ask_for_the_archived_tournaments("croquetscores.com", 1.0)
        .await;
}

/// Asks for the first page of the archived tournaments of `website`.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_archived_tournaments` says.
#[when(expr = "the archived tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_archived_tournaments(&website, 1.0).await;
}

// Any number is a page for this step, so that one that cannot be asked for can be asked for and
// refused.
/// Asks for page `page` of the archived tournaments of croquetscores.com.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_archived_tournaments` says.
#[when(expr = "page {float} of the archived tournaments is asked for")]
async fn page_asked_for(world: &mut Accounts, page: f64) {
    world
        .ask_for_the_archived_tournaments("croquetscores.com", page)
        .await;
}

/// Checks the tournament `name` is answered as archived, and once.
///
/// # Panics
///
/// Where it is not answered or is answered more than once, or no tournament called `name` was
/// created, nothing was answered, the archived tournaments not having been asked for or the asking
/// having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as archived")]
fn answered(world: &mut Accounts, name: String) {
    assert_eq!(world.the_archived_called(&name).len(), 1);
}

/// Checks the tournament `name` is not answered as archived.
///
/// # Panics
///
/// Where it is answered, or no tournament called `name` was created, nothing was answered, the
/// archived tournaments not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not answered as archived")]
fn not_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.the_archived_called(&name).len(), 0);
}

/// Checks the tournament `name` is answered as archived at `written`.
///
/// # Panics
///
/// Where it is not answered once, it is answered as archived at another moment, `written` is not a
/// moment, or no tournament called `name` was created, nothing was answered, the archived
/// tournaments not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as archived at {string}")]
fn archived_at(world: &mut Accounts, name: String, written: String) {
    let called = world.the_archived_called(&name);
    assert_eq!(called.len(), 1, "{name} is not answered.");
    assert_eq!(called[0].archived_at, moment(&written));
}

/// Checks the tournament answered first or second is `name`.
///
/// # Panics
///
/// Where another is answered there or none, or no tournament called `name` was created, nothing was
/// answered, the archived tournaments not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) archived tournament answered is "(.*)"$"#)]
fn in_place(world: &mut Accounts, which: String, name: String) {
    let place = usize::from(which != "first");
    let id = world.tournament_named(&name);
    assert_eq!(
        world
            .the_archived_answered()
            .get(place)
            .map(|each| each.tournament_id.as_str()),
        Some(id.value())
    );
}

/// Checks how many archived tournaments are answered.
///
/// # Panics
///
/// Where another number are answered, or where nothing was answered, the archived tournaments not
/// having been asked for or the asking having been refused.
#[then(regex = r"^(\d+) archived tournaments? (?:is|are) answered$")]
fn how_many(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_archived_answered().len(), count);
}
