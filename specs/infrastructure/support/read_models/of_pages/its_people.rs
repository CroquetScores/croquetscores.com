//! The steps of what the public pages of a tournament are told of it, in
//! `support/read_models/of_pages.rs`: its people as the pages name them, and the names of its
//! players.

use crate::held_tournaments::{HeldTournaments, quoted};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::TournamentPages as _;
use cucumber::{then, when};
use std::collections::HashMap;
use std::sync::Arc;

/// Checks the teams the pages name are those `said` names, in that order.
///
/// # Panics
///
/// Where nobody was asked for, or the asking failed, as `HeldTournaments::people_read` says; or
/// where the teams are any others, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the teams of the pages are (.+)$")]
fn the_teams_of_the_pages_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .people_read()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the pages name no teams.
///
/// # Panics
///
/// Where nobody was asked for, or the asking failed, as `HeldTournaments::people_read` says; or
/// where they name a team.
#[then(expr = "the pages have no teams")]
fn the_pages_have_no_teams(world: &mut HeldTournaments) {
    assert_eq!(world.people_read().teams, Vec::new());
}

/// Checks the team `name` of the pages is archived.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it is not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} of the pages is archived")]
fn team_of_the_pages_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.team_of_the_pages(&name).archived);
}

/// Checks the team `name` of the pages is not archived.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it is archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} of the pages is not archived")]
fn team_of_the_pages_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.team_of_the_pages(&name).archived);
}

/// Checks the team `name` of the pages is known for short as `short`.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it is known for short by another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} of the pages is known for short as {string}")]
fn team_of_the_pages_known_for_short(world: &mut HeldTournaments, name: String, short: String) {
    assert_eq!(world.team_of_the_pages(&name).short_name, short);
}

/// Checks the team `name` of the pages flies the flag `flag`.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it flies another flag, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} of the pages flies the flag {string}")]
fn team_of_the_pages_flies(world: &mut HeldTournaments, name: String, flag: String) {
    assert_eq!(world.team_of_the_pages(&name).flag, Some(flag));
}

/// Checks the team `name` of the pages flies no flag.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it flies one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} of the pages flies no flag")]
fn team_of_the_pages_flies_no_flag(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.team_of_the_pages(&name).flag, None);
}

/// Checks the team `name` of the pages has the players `said` names, in that order.
///
/// # Panics
///
/// Where no team called `name` was read, or nobody was asked for, or the asking failed, as
/// `HeldTournaments::people_read` says; or where it has any other players, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)" of the pages has the players (.+)$"#)]
fn team_of_the_pages_has_the_players(world: &mut HeldTournaments, name: String, said: String) {
    let read: Vec<&str> = world
        .team_of_the_pages(&name)
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

// In no order of their own: the pages that list them put them in theirs.
/// Checks `name` is one of the players the pages name.
///
/// # Panics
///
/// Where nobody was asked for, or the asking failed, as `HeldTournaments::people_read` says; or
/// where `name` is not among the players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is one of the players of the pages")]
fn one_of_the_players_of_the_pages(world: &mut HeldTournaments, name: String) {
    let read = &world.people_read().players;
    assert!(read.iter().any(|each| each.name == name), "{read:?}");
}

/// Checks the pages name no players.
///
/// # Panics
///
/// Where nobody was asked for, or the asking failed, as `HeldTournaments::people_read` says; or
/// where they name a player.
#[then(expr = "the pages have no players")]
fn the_pages_have_no_players(world: &mut HeldTournaments) {
    assert_eq!(world.people_read().players, Vec::new());
}

/// Reads back the names of the players of the tournament `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created, the scenario's database cannot be made or
/// reached, or the reading fails.
#[when(expr = "the names of the players of {string} are read back")]
async fn names_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let names = standing
        .unit_of_work
        .in_transaction(|| async { pages.names_of_players(&id).await })
        .await
        .expect("read back");
    world.of_pages.names = Some(names);
}

impl HeldTournaments {
    /// The names of the players read, by their ids.
    ///
    /// # Panics
    ///
    /// Where no names of players were asked for.
    fn names_read(&self) -> &HashMap<String, String> {
        self.of_pages
            .names
            .as_ref()
            .expect("No names of players were asked for.")
    }

    /// The id of the player the scenario made as `name` in `tournament`, as it is written.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was made in `tournament`.
    pub(super) fn player_made(&self, name: &str, tournament: &str) -> String {
        let (_, id) = self
            .games
            .players
            .iter()
            .find(|(key, _)| *key == format!("{name} of {tournament}"))
            .unwrap_or_else(|| panic!("No player called {name} was made in {tournament}."));
        id.value().to_owned()
    }
}

/// Checks the player `player` of `tournament` is named `name`.
///
/// # Panics
///
/// Where no player called `player` was made in `tournament`, or no names of players were asked for,
/// or where the player is named anything else, or not at all.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name of the player {string} of {string} is {string}")]
fn name_of_player(world: &mut HeldTournaments, player: String, tournament: String, name: String) {
    let id = world.player_made(&player, &tournament);
    assert_eq!(world.names_read().get(&id), Some(&name));
}

/// Checks the player `player` of `tournament` is not named.
///
/// # Panics
///
/// Where no player called `player` was made in `tournament`, or no names of players were asked for,
/// or where the player is named.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of {string} is not named")]
fn player_not_named(world: &mut HeldTournaments, player: String, tournament: String) {
    let id = world.player_made(&player, &tournament);
    assert_eq!(world.names_read().get(&id), None);
}
