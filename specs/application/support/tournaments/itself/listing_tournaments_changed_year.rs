//! The steps of asking for the tournaments that changed year, over the world of the application's
//! features about accounts and tournaments: askings sent through the mediator the application's
//! tournaments are stood up in, with nobody signed in, and what each tournament on the page
//! answered. What the scenario says of the moment and the size of a page is said in the steps of a
//! year's tournaments, and so is what the page says besides its tournaments
//! (`support/tournaments/for_apps/listing_tournaments_for_apps.rs`), since the two are answered in
//! the same terms. A tournament is answered by its id, so the steps here find it by the name the
//! scenario created it with. Included by the steps of asking for the tournaments that changed year.
use croquetscores_application::operations::tournaments::itself::tournaments_changed_year::{
    TournamentYearChanged, TournamentsChangedYear,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Asks for page `page` of the tournaments that changed year on `website`, and keeps what was
    /// answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_tournaments_changed_year(&mut self, website: &str, page: f64) {
        let outcome = self
            .mediator()
            .query(TournamentsChangedYear {
                website: website.to_owned(),
                changed_since: self.tournaments.changed_since_asked,
                page,
                // A page of 100 where the scenario says nothing, as the feature says, and not the
                // handler's most: the feature is what the scenarios are held to.
                page_size: self.tournaments.page_size_asked.unwrap_or(100.0),
            })
            .await;
        self.tournaments.page_changed_year = self.answered_or_refused(outcome);
        self.tournaments.page_for_apps = None;
        self.tournaments.page_archived = None;
        self.tournaments.listed_of_website = None;
    }

    /// The tournaments the last asking answered as having changed year.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_tournaments_changed_year(&self) -> &[TournamentYearChanged] {
        &self
            .tournaments
            .page_changed_year
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
            .tournaments
    }

    /// The one tournament called `name` answered as having changed year.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, nothing was answered, or `name` is answered
    /// other than once.
    fn the_tournament_changed_year(&self, name: &str) -> &TournamentYearChanged {
        let id = self.tournament_named(name);
        let them: Vec<&TournamentYearChanged> = self
            .the_tournaments_changed_year()
            .iter()
            .filter(|each| each.tournament_id == id.value())
            .collect();
        assert_eq!(them.len(), 1, "{} are {name}.", them.len());
        them[0]
    }
}

/// Asks for the first page of the tournaments that changed year on `croquetscores.com`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments that changed year are asked for")]
async fn asked_for(world: &mut Accounts) {
    world
        .ask_for_the_tournaments_changed_year("croquetscores.com", 1.0)
        .await;
}

/// Asks for the first page of the tournaments that changed year on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments that changed year on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world
        .ask_for_the_tournaments_changed_year(&website, 1.0)
        .await;
}

// Any number is a page for this step, so that one that cannot be asked for can be asked for and
// refused.
/// Asks for page `page` of the tournaments that changed year on `croquetscores.com`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "page {float} of the tournaments that changed year is asked for")]
async fn page_asked_for(world: &mut Accounts, page: f64) {
    world
        .ask_for_the_tournaments_changed_year("croquetscores.com", page)
        .await;
}

/// Checks `name` is answered as having changed year.
///
/// # Panics
///
/// Where no tournament called `name` was created, nothing was answered, or `name` is answered
/// other than once.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as having changed year")]
fn answered(world: &mut Accounts, name: String) {
    world.the_tournament_changed_year(&name);
}

/// Checks `name` is not answered as having changed year.
///
/// # Panics
///
/// Where `name` is answered, no tournament called `name` was created, or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not answered as having changed year")]
fn not_answered(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert!(
        world
            .the_tournaments_changed_year()
            .iter()
            .all(|each| each.tournament_id != id.value()),
        "{name} is answered."
    );
}

/// Checks how many tournaments are answered as having changed year.
///
/// # Panics
///
/// Where another number are answered, or nothing was answered.
#[then(regex = r"^(\d+) tournaments? (?:is|are) answered as having changed year$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_tournaments_changed_year().len(), count);
}

/// Checks which tournament is answered in the place `ordinal` names.
///
/// # Panics
///
/// Where another tournament is answered there, none is, no tournament called `name` was created,
/// or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (first|second|third) tournament answered as having changed year is "([^"]*)"$"#
)]
fn answered_in_order(world: &mut Accounts, ordinal: String, name: String) {
    let place = ["first", "second", "third"]
        .iter()
        .position(|each| *each == ordinal)
        .expect("an ordinal");
    let tournament = world
        .the_tournaments_changed_year()
        .get(place)
        .unwrap_or_else(|| panic!("No {ordinal} is answered."));
    assert_eq!(
        tournament.tournament_id,
        world.tournament_named(&name).value()
    );
}

/// Checks the year `name` is answered as having been in before.
///
/// # Panics
///
/// Where it is answered as another year, or as `the_tournament_changed_year` does: no tournament
/// called `name` was created, nothing was answered, or `name` is answered other than once.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as having been in {int} before")]
fn previous_year(world: &mut Accounts, name: String, year: i32) {
    assert_eq!(world.the_tournament_changed_year(&name).previous_year, year);
}

/// Checks the year `name` is answered as being in now.
///
/// # Panics
///
/// Where it is answered as another year, or as `the_tournament_changed_year` does: no tournament
/// called `name` was created, nothing was answered, or `name` is answered other than once.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as in {int} now")]
fn new_year(world: &mut Accounts, name: String, year: i32) {
    assert_eq!(world.the_tournament_changed_year(&name).new_year, year);
}

/// Checks the moment `name` is answered as having changed year at.
///
/// # Panics
///
/// Where it is answered as another moment, `written` cannot be read as a moment, or as
/// `the_tournament_changed_year` does: no tournament called `name` was created, nothing was
/// answered, or `name` is answered other than once.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as having changed year at {string}")]
fn changed_year_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_tournament_changed_year(&name).changed_at,
        moment(&written)
    );
}
