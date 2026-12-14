//! The steps of listing the tournaments played in countries the world rankings do not list, over
//! the world of the application's features about tournaments and the world rankings: the countries
//! the lists name as the scenario says they do, listings asked through the mediator the
//! application's tournaments are stood up in, and what they answered. Included by the steps of
//! listing them.
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::{
    TournamentInUnlistedCountry, TournamentsInUnlistedCountries,
};
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::world_rankings::sport_called;

impl Accounts {
    /// The tournaments the last listing answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or the last listing was refused.
    fn the_unlisted(&self) -> &[TournamentInUnlistedCountry] {
        self.world_rankings
            .unlisted
            .as_deref()
            .unwrap_or_else(|| panic!("Listing was refused: {:?}.", self.failure))
    }

    /// Every tournament called `name` the last listing answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or the last listing was refused.
    fn unlisted_called(&self, name: &str) -> Vec<&TournamentInUnlistedCountry> {
        self.the_unlisted()
            .iter()
            .filter(|each| each.name == name)
            .collect()
    }

    /// The one tournament called `name` the last listing answered.
    ///
    /// # Panics
    ///
    /// Where `name` is answered other than once, nothing has been listed yet, or the last listing
    /// was refused.
    fn the_one_unlisted_called(&self, name: &str) -> &TournamentInUnlistedCountry {
        let called = self.unlisted_called(name);
        assert_eq!(called.len(), 1, "{} are called {name}.", called.len());
        called[0]
    }
}

/// Has the world rankings list of the sport `which` name the country called `name`.
///
/// # Panics
///
/// Where the site has no country called `name`, or the lock on the countries named is poisoned.
/// Where the domain's tables of countries are not ones that make countries, which is a fault in
/// them (`Countries::there_are`).
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the (Association Croquet|Golf Croquet) world rankings list names the country "([^"]*)"$"#
)]
fn the_list_names_the_country(world: &mut Accounts, which: String, name: String) {
    let code = Countries::there_are()
        .all()
        .into_iter()
        .find(|each| each.name() == name)
        .unwrap_or_else(|| panic!("The site has no country {name}."))
        .code()
        .to_owned();
    let sport = sport_called(&which.to_lowercase());
    world
        .world_rankings
        .listed_countries
        .named
        .lock()
        .expect("the countries named")
        .entry(sport)
        .or_default()
        .insert(code);
}

/// Lists the tournaments in unlisted countries as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the tournaments in unlisted countries"
)]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let outcome = world
        .mediator()
        .query(TournamentsInUnlistedCountries {
            account: account.value().to_owned(),
        })
        .await;
    world.world_rankings.unlisted = world.answered_or_refused(outcome);
}

/// Checks `name` is answered once.
///
/// # Panics
///
/// Where `name` is answered other than once, nothing has been listed yet, or the last listing was
/// refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.unlisted_called(&name).len(), 1);
}

/// Checks `name` is not answered.
///
/// # Panics
///
/// Where `name` is answered, nothing has been listed yet, or the last listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.unlisted_called(&name).len(), 0);
}

/// Checks how many tournaments are answered.
///
/// # Panics
///
/// Where another number are answered, nothing has been listed yet, or the last listing was refused.
#[then(expr = "{int} tournament(s) is/are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_unlisted().len(), count);
}

/// Checks the code of the country `name` is answered as played in.
///
/// # Panics
///
/// Where it is answered as another, `name` is answered other than once, nothing has been listed
/// yet, or the last listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as played in the country {string}")]
fn answered_as_in_the_country(world: &mut Accounts, name: String, country: String) {
    assert_eq!(world.the_one_unlisted_called(&name).country, country);
}

/// Checks the name of the country `name` is answered as played in.
///
/// # Panics
///
/// Where it is answered as another, `name` is answered other than once, nothing has been listed
/// yet, or the last listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as played in {string}")]
fn answered_as_in(world: &mut Accounts, name: String, country: String) {
    assert_eq!(world.the_one_unlisted_called(&name).country_name, country);
}

/// Checks the address `name` is answered as found at.
///
/// # Panics
///
/// Where it is answered as another, `name` is answered other than once, nothing has been listed
/// yet, or the last listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as found at {string}")]
fn answered_as_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.the_one_unlisted_called(&name).address, address);
}

const PLACES: [&str; 3] = ["first", "second", "third"];

/// Checks which tournament is answered in the place `place` names.
///
/// # Panics
///
/// Where another tournament or none is answered there, `place` is not first, second or third,
/// nothing has been listed yet, or the last listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} tournament answered is {string}")]
fn the_place_answered_is(world: &mut Accounts, place: String, name: String) {
    let at = PLACES
        .iter()
        .position(|each| *each == place)
        .unwrap_or_else(|| panic!("There is no {place} place."));
    assert_eq!(
        world.the_unlisted().get(at).map(|each| each.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the last listing was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "listing the tournaments in unlisted countries is refused with {string}")]
fn refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}
