//! The steps of a tournament's teams, their players and its competitions, in
//! `support/read_models/in_tournaments.rs`: what an app is told.

use crate::held_tournaments::{HeldTournaments, Lookup, quoted};
use croquetscores_application::operations::tournaments::itself::tournament_contents::CompetitionOfApps;
use cucumber::{then, when};

use super::ITS_WEBSITE;

/// Asks for `tournament` as an app would, on the website every tournament is on.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, the scenario's database cannot be made, or
/// the asking fails, as `HeldTournaments::ask_for_an_app` says.
#[when(expr = "{string} is read for an app")]
pub(super) async fn read_for_an_app(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(ITS_WEBSITE, &id).await;
}

/// Asks for `tournament` as an app would, on the website `website`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, the scenario's database cannot be made, or
/// the asking fails, as `HeldTournaments::ask_for_an_app` says.
#[when(expr = "{string} is read for an app on the website {string}")]
async fn read_for_an_app_on(world: &mut HeldTournaments, tournament: String, website: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(&website, &id).await;
}

/// Asks for a tournament there is not, as an app would.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_an_app` says.
#[when(expr = "a tournament there is not is read for an app")]
async fn none_read_for_an_app(world: &mut HeldTournaments) {
    world
        .ask_for_an_app(ITS_WEBSITE, "tournament/there-is-not")
        .await;
}

/// Asks for the competition `name` of `tournament`, as an app would.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, no tournament called `tournament`
/// was created, the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "the competition {string} of {string} is read for an app")]
async fn competition_read_for_an_app(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&tournament);
    world.ask_for_a_competition(&of, &competition).await;
}

/// Asks for the competition `name` of `tournament` as one of the tournament `other`, as an app
/// would.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, no tournament called `other` was
/// created, the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "the competition {string} of {string} is read for an app as one of {string}")]
async fn competition_read_as_one_of(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    other: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&other);
    world.ask_for_a_competition(&of, &competition).await;
}

/// Asks for a competition of a tournament there is not, as an app would.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "a competition of a tournament there is not is read for an app")]
async fn competition_of_none_read(world: &mut HeldTournaments) {
    world
        .ask_for_a_competition("tournament/there-is-not", "competition/there-is-not")
        .await;
}

/// Checks the tournament asked for was not found.
///
/// # Panics
///
/// Where no tournament was asked for, or one was read.
#[then(expr = "no tournament is read")]
fn no_tournament_is_read(world: &mut HeldTournaments) {
    assert_eq!(world.in_it.read, Lookup::NothingFound);
}

/// Checks the players read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other players were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players read are (.+)$")]
fn the_players_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks no players were read.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or players were read.
#[then(expr = "no players are read")]
fn no_players_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().players, Vec::new());
}

/// Checks the player `name` was read with the world ranking name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// another world ranking name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the world ranking name {string}")]
fn player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    said: String,
) {
    assert_eq!(world.player_read(&name).world_ranking_name, said);
}

/// Checks the player `name` was read with the handicap `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// no handicap or another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the handicap {string}")]
fn player_read_with_the_handicap(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).handicap, Some(said));
}

/// Checks the player `name` was read with no handicap.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with a
/// handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with no handicap")]
fn player_read_with_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_read(&name).handicap, None);
}

/// Checks the player `name` was read representing `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read
/// representing nothing or something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read representing {string}")]
fn player_read_representing(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).representing, Some(said));
}

/// Checks the player `name` was read with the place `place` in the tournament's order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// another place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the place {int}")]
fn player_read_with_the_place(world: &mut HeldTournaments, name: String, place: u32) {
    assert_eq!(world.player_read(&name).position, place);
}

/// Checks the teams read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other teams were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the teams read are (.+)$")]
fn the_teams_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the team `name` was read with the short name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// another short name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is read with the short name {string}")]
fn team_read_with_the_short_name(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.team_read(&name).short_name, said);
}

/// Checks the team `name` was read with the players `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// other players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)" is read with the players (.+)$"#)]
fn team_read_with_the_players(world: &mut HeldTournaments, name: String, said: String) {
    let read: Vec<&str> = world
        .team_read(&name)
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the team `name` was read with no players.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is read with no players")]
fn team_read_with_no_players(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.team_read(&name).players, Vec::new());
}

/// Checks the player `name` of the team `team` was read with the world ranking name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team or its player was not read, or the
/// player was read with another world ranking name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the player {string} of the team {string} is read with the world ranking name {string}"
)]
fn team_player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    said: String,
) {
    let player = world
        .team_read(&team)
        .players
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} was not read."));
    assert_eq!(player.world_ranking_name, said);
}

/// Checks the competitions read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other competitions were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competitions read are (.+)$")]
fn the_competitions_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks no competitions were read.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or competitions were read.
#[then(expr = "no competitions are read")]
fn no_competitions_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().competitions, Vec::new());
}

/// Checks the competition `name` was read as one of `kind`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the competition was not read, or was read
/// as another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition "([^"]*)" is read as an? (block|swiss|knockout|test)$"#)]
fn competition_read_as(world: &mut HeldTournaments, name: String, kind: String) {
    assert_eq!(world.competition_read(&name).kind, kind);
}

/// Checks the competition `name` was read at the address `address`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the competition was not read, or was read
/// at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is read at the address {string}")]
fn competition_read_at(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.competition_read(&name).address, address);
}

/// Checks the competition asked for was found.
///
/// # Panics
///
/// Where no competition was asked for, or it was not found.
#[then(expr = "the competition is found")]
fn the_competition_is_found(world: &mut HeldTournaments) {
    assert!(
        matches!(
            world.in_it.competition,
            Some(CompetitionOfApps::Competition { .. })
        ),
        "{:?}",
        world.in_it.competition
    );
}

/// Checks the tournament asked for was found without the competition.
///
/// # Panics
///
/// Where no competition was asked for, or something else was found.
#[then(expr = "no competition is found")]
fn no_competition_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoCompetition)
    );
}

/// Checks the tournament of the competition asked for was not found.
///
/// # Panics
///
/// Where no competition was asked for, or something else was found.
#[then(expr = "no tournament is found")]
fn no_tournament_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoTournament)
    );
}
