//! The steps of a tournament's teams, their players and its competitions, in
//! `support/read_models/in_tournaments.rs`: what the players' pages are told.

use crate::held_tournaments::HeldTournaments;
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::TournamentPages as _;
use cucumber::{given, then, when};
use std::sync::Arc;

// A refusal is what some scenarios are about, so it is kept to be asked of.
/// Reads back the people of `tournament` for its pages, keeping a refusal.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the scenario's database cannot be made,
/// as `HeldTournaments::standing` says.
#[when(expr = "the people of {string} are read back for its pages")]
async fn people_read_back(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let people = standing
        .unit_of_work
        .in_transaction(|| async { pages.people_of(&id).await })
        .await;
    world.in_it.people = Some(people.map_err(|failure| failure.to_string()));
}

// As a player kept before slugs were is, which no event of the scenario's can make.
/// Loses the slug kept for the player `name` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added, they are not a player of `tournament`, or the
/// scenario's database cannot be made or does not take the change.
#[given(expr = "the slug kept for {string} of {string} is lost")]
async fn slug_lost(world: &mut HeldTournaments, name: String, tournament: String) {
    let (_, of, player) = world.the_player_made(&name).clone();
    assert_eq!(of, tournament, "{name} is not a player of {tournament}.");
    let standing = world.standing().await;
    sqlx::query("update tournament_players set slug = null where player_id = $1")
        .bind(player["playerId"].as_str())
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

/// Checks the player `name` was read for the pages with no slug.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read with a slug,
/// as `HeldTournaments::player_of_the_pages` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with no slug")]
fn read_with_no_slug(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_of_the_pages(&name).slug, None);
}

/// Checks reading the people back for the pages was refused.
///
/// # Panics
///
/// Where nobody was asked for, or they were read back.
#[then(expr = "the people are not read back")]
fn people_not_read_back(world: &mut HeldTournaments) {
    assert!(
        matches!(world.in_it.people, Some(Err(_))),
        "{:?}",
        world.in_it.people
    );
}

/// Checks the player `name` was read for the pages as archived.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read as archived")]
fn read_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.player_of_the_pages(&name).archived);
}

/// Checks the player `name` of the team `team` was read for the pages with the slug `slug`.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read with no slug
/// or another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the team {string} is read with the slug {string}")]
fn team_player_read_with_the_slug(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    slug: String,
) {
    assert_eq!(
        world.team_player_of_the_pages(&name, &team).slug,
        Some(slug)
    );
}

/// Checks the player `name` of the team `team` was read for the pages as archived.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the team {string} is read as archived")]
fn team_player_read_as_archived(world: &mut HeldTournaments, name: String, team: String) {
    assert!(world.team_player_of_the_pages(&name, &team).archived);
}
