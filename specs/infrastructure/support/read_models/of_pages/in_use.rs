//! The steps of what the public pages of a tournament are told of it, in
//! `support/read_models/of_pages.rs`: its competitions in use.

use crate::held_tournaments::{HeldTournaments, quoted};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::TournamentPages as _;
use cucumber::{then, when};
use std::sync::Arc;

/// Reads back the competitions in use of the tournament `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created, the scenario's database cannot be made or
/// reached, or the reading fails.
#[when(expr = "the competitions in use of {string} are read back")]
async fn in_use_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let in_use = standing
        .unit_of_work
        .in_transaction(|| async { pages.competitions_in_use(&id).await })
        .await
        .expect("read back");
    world.of_pages.in_use = Some(in_use);
}

/// Checks the competitions in use are those `said` names, in that order.
///
/// # Panics
///
/// Where no competitions in use were asked for, or where they are any others, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competitions in use are (.+)$")]
fn the_competitions_in_use_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<String> = world
        .in_use()
        .iter()
        .map(|each| world.competition_called(&each.id))
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks no competitions are in use.
///
/// # Panics
///
/// Where no competitions in use were asked for, or where one is in use.
#[then(expr = "no competitions are in use")]
fn no_competitions_are_in_use(world: &mut HeldTournaments) {
    assert_eq!(world.in_use(), Vec::new());
}

/// Checks the competition in use `name` is of the kind `kind`.
///
/// # Panics
///
/// Where no competitions in use were asked for, or `name` is not among them, or where it is of
/// another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition in use "([^"]*)" is an? (block|knockout|test)$"#)]
fn competition_in_use_is(world: &mut HeldTournaments, name: String, kind: String) {
    assert_eq!(world.the_competition_in_use(&name).kind, kind);
}

/// Checks the competition in use `name` is between no teams.
///
/// # Panics
///
/// Where no competitions in use were asked for, or `name` is not among them, or where it names a
/// team.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition in use {string} has no teams")]
fn competition_in_use_has_no_teams(world: &mut HeldTournaments, name: String) {
    let found = world.the_competition_in_use(&name);
    assert_eq!((found.first_team, found.second_team), (None, None));
}

/// Checks the competition in use `name` is expected to have `matches` matches.
///
/// # Panics
///
/// Where no competitions in use were asked for, or `name` is not among them, or where it is
/// expected to have another number, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition in use {string} is expected to have {int} matches")]
fn competition_in_use_expected(world: &mut HeldTournaments, name: String, matches: u32) {
    assert_eq!(
        world.the_competition_in_use(&name).expected_matches,
        Some(matches)
    );
}

/// Checks the matches of the competition in use `name` are the best of `games`.
///
/// # Panics
///
/// Where no competitions in use were asked for, or `name` is not among them, or where they are the
/// best of another number, or it has no best-of.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition in use {string} has matches the best of {int}")]
fn competition_in_use_best_of(world: &mut HeldTournaments, name: String, games: u32) {
    assert_eq!(world.the_competition_in_use(&name).best_of, Some(games));
}

/// Checks the competition in use `name` has no best-of of a test.
///
/// # Panics
///
/// Where no competitions in use were asked for, or `name` is not among them, or where it has one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition in use {string} has no best-of of a test")]
fn competition_in_use_no_best_of(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_competition_in_use(&name).best_of, None);
}

// Each team by the id the tournament keeps it by, found by the name it was added with.
/// Checks the competition in use `name` is between the teams `first` and `second` of `tournament`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created or its events cannot be read back, where it
/// has no team called `first` or `second`, where no competitions in use were asked for, or `name`
/// is not among them, or where the competition is between any other teams. Where
/// `HeldTournaments::the_tournament` does, as it says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the competition in use {string} is between the teams {string} and {string} of {string}"
)]
fn competition_in_use_is_between(
    world: &mut HeldTournaments,
    name: String,
    first: String,
    second: String,
    tournament: String,
) {
    let of = world.the_tournament(&tournament);
    let team = |called: &str| {
        of.teams()
            .into_iter()
            .find(|each| each.name().as_str() == called)
            .unwrap_or_else(|| panic!("{tournament} has no team called {called}."))
            .id()
            .value()
            .to_owned()
    };
    let found = world.the_competition_in_use(&name);
    assert_eq!(
        (found.first_team, found.second_team),
        (Some(team(&first)), Some(team(&second)))
    );
}
