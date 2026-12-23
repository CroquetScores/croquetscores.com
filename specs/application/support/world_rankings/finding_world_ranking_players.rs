//! The steps of finding the world ranking players a name typed may be, over the world of the
//! application's features about the world rankings (`support/world_rankings/world_rankings.rs`):
//! the players put straight into what keeps them, as an import would have left them, since what is
//! found among them is the scenario's subject and not how they came to be there, and what was
//! found, or what finding was refused with. Included by the steps of the feature about finding
//! them.
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::{
    PlayersMatching, WorldRankingPlayersMatching,
};
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::world_rankings::sport_called;

impl Accounts {
    /// Finds the world ranking players of the sport written as `sport` matching `typed`, and keeps
    /// what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the finding.
    async fn find(&mut self, sport: &str, typed: &str) {
        let outcome = self
            .mediator()
            .query(WorldRankingPlayersMatching {
                sport: sport.to_owned(),
                typed: typed.to_owned(),
            })
            .await;
        self.world_rankings.matched = self.answered_or_refused(outcome);
    }

    /// What the last finding answered.
    ///
    /// # Panics
    ///
    /// Where finding them was refused, or nothing has been found yet.
    fn found(&self) -> &PlayersMatching {
        self.world_rankings
            .matched
            .as_ref()
            .unwrap_or_else(|| panic!("Finding them was refused: {:?}.", self.failure))
    }

    /// The names of the players the last finding answered, in the order it answered them.
    ///
    /// # Panics
    ///
    /// Where finding them was refused, or nothing has been found yet.
    fn names_found(&self) -> Vec<&str> {
        self.found()
            .players
            .iter()
            .map(|player| player.name.as_str())
            .collect()
    }

    /// The name and country of each player the last finding answered, in the order it answered
    /// them.
    ///
    /// # Panics
    ///
    /// Where finding them was refused, or nothing has been found yet.
    fn found_with_countries(&self) -> Vec<(&str, Option<&str>)> {
        self.found()
            .players
            .iter()
            .map(|player| (player.name.as_str(), player.country.as_deref()))
            .collect()
    }
}

/// Puts a player of `sport` called `name` straight into what keeps them.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, or putting them in fails.
#[given(regex = r#"^the (association croquet|golf croquet) players include "([^"]*)"$"#)]
async fn players_include(world: &mut Accounts, sport: String, name: String) {
    world
        .world_ranking_players_kept()
        .put_in(sport_called(&sport), &name)
        .await;
}

/// A golf croquet player of the country the scenario says, which is how two of one name are told
/// apart, put in whether or not a player of that name is there already. Here for the feature about
/// listing the players for apps as well, which includes this module, so that the step is defined
/// once for both.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, or putting them in fails.
#[given(regex = r#"^the golf croquet players include "([^"]*)" from "([^"]*)"$"#)]
async fn players_include_from(world: &mut Accounts, name: String, country: String) {
    world
        .world_ranking_players_kept()
        .put_in_from(&name, &country)
        .await;
}

// Put in as any is, and then given a country, which is what an association croquet player has once
// the rankings' list has been read since they were added.
/// An association croquet player of the country the scenario says.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, or putting them in or giving
/// them a country fails.
#[given(regex = r#"^the association croquet players include "([^"]*)" from "([^"]*)"$"#)]
async fn association_croquet_players_include_from(
    world: &mut Accounts,
    name: String,
    country: String,
) {
    let kept = world.world_ranking_players_kept();
    kept.put_in(WorldRankingSport::AssociationCroquet, &name)
        .await;
    kept.is_from(WorldRankingSport::AssociationCroquet, &name, &country)
        .await;
}

/// Each with a first name of its own, so that every one is a different name.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, or putting them in fails.
#[given(
    regex = r#"^the (association croquet|golf croquet) players include (\d+) players with the surname "([^"]*)"$"#
)]
async fn players_include_with_surname(
    world: &mut Accounts,
    sport: String,
    count: usize,
    surname: String,
) {
    for each in 1..=count {
        world
            .world_ranking_players_kept()
            .put_in(sport_called(&sport), &format!("Player{each} {surname}"))
            .await;
    }
}

/// Finds the players of `sport` matching `typed`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the finding.
#[when(regex = r#"^the (association croquet|golf croquet) players matching "([^"]*)" are found$"#)]
async fn found_for(world: &mut Accounts, sport: String, typed: String) {
    let code = sport_called(&sport).code();
    world.find(code, &typed).await;
}

/// Finds the players matching `typed` of the sport written as `sport`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the finding.
#[when(expr = "the players matching {string} are found for the sport {string}")]
async fn found_for_the_sport(world: &mut Accounts, typed: String, sport: String) {
    world.find(&sport, &typed).await;
}

/// Checks `name` is among the players found.
///
/// # Panics
///
/// Where they are not, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among the players found")]
fn is_among(world: &mut Accounts, name: String) {
    let names = world.names_found();
    assert!(names.contains(&name.as_str()), "Found {names:?}.");
}

/// Checks a player called `name` from `country` is among the players found.
///
/// # Panics
///
/// Where nobody is, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} from {string} is among the players found")]
fn is_among_from(world: &mut Accounts, name: String, country: String) {
    let found = world.found_with_countries();
    assert!(
        found.contains(&(name.as_str(), Some(country.as_str()))),
        "Found {found:?}."
    );
}

/// Checks a player called `name` from no country is among the players found.
///
/// # Panics
///
/// Where nobody is, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among the players found from no country")]
fn is_among_from_no_country(world: &mut Accounts, name: String) {
    let found = world.found_with_countries();
    assert!(found.contains(&(name.as_str(), None)), "Found {found:?}.");
}

/// Checks `name` is not among the players found.
///
/// # Panics
///
/// Where they are, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not among the players found")]
fn is_not_among(world: &mut Accounts, name: String) {
    let names = world.names_found();
    assert!(!names.contains(&name.as_str()), "Found {names:?}.");
}

/// Checks nobody was found.
///
/// # Panics
///
/// Where somebody was, finding them was refused, or nothing has been found yet.
#[then(expr = "nobody is found")]
fn nobody_is_found(world: &mut Accounts) {
    assert_eq!(world.names_found(), Vec::<&str>::new());
}

/// Checks `name` is the first found.
///
/// # Panics
///
/// Where another is or nobody is, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player found is {string}")]
fn the_first_found_is(world: &mut Accounts, name: String) {
    assert_eq!(world.names_found().first(), Some(&name.as_str()));
}

/// Checks the first found is called `name` and is from `country`.
///
/// # Panics
///
/// Where another is or nobody is, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first found is {string} from {string}")]
fn the_first_found_is_from(world: &mut Accounts, name: String, country: String) {
    assert_eq!(
        world.found_with_countries().first(),
        Some(&(name.as_str(), Some(country.as_str())))
    );
}

/// Checks how many players were found.
///
/// # Panics
///
/// Where another number were, finding them was refused, or nothing has been found yet.
#[then(expr = "{int} players are found")]
fn so_many_are_found(world: &mut Accounts, count: usize) {
    assert_eq!(world.found().players.len(), count);
}

/// Checks the finding says the name typed is known.
///
/// # Panics
///
/// Where it says it is not, finding them was refused, or nothing has been found yet.
#[then(expr = "the name is known")]
fn the_name_is_known(world: &mut Accounts) {
    assert!(world.found().known);
}

/// Checks the finding says the name typed is not known.
///
/// # Panics
///
/// Where it says it is, finding them was refused, or nothing has been found yet.
#[then(expr = "the name is not known")]
fn the_name_is_not_known(world: &mut Accounts) {
    assert!(!world.found().known);
}

/// Checks the last finding was refused with `code`.
///
/// # Panics
///
/// Where it was refused with another code, or not refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "finding them is refused with {string}")]
fn finding_them_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}
