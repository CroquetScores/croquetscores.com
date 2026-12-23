//! The steps of what the public pages of a tournament are told of it, in
//! `support/read_models/of_pages.rs`: the players of a competition, as its page names them.

use crate::held_tournaments::{HeldTournaments, quoted};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::TournamentPages as _;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use cucumber::{given, then, when};
use std::sync::Arc;

/// Made as the steps of a competition's games make a player, and remembered where they remember
/// theirs, so that the player can be entered in a competition by the same words.
///
/// # Panics
///
/// As `HeldTournaments::done_to` does: where no tournament called `tournament` was created, it
/// cannot be read back, or it refuses the player; or where what it records cannot be projected.
/// Otherwise never in practice: only where `Tournament::add_player` does, and it says why it does
/// not.
#[given(expr = "the player {string} with the handicap {string} is made in {string}")]
async fn player_made_with_handicap(
    world: &mut HeldTournaments,
    name: String,
    handicap: String,
    tournament: String,
) {
    let id = TournamentPlayerId::mint();
    world
        .games
        .players
        .push((format!("{name} of {tournament}"), id.clone()));
    world
        .done_to(&tournament, |each, by, at| {
            let details = TournamentPlayerDetails {
                name: &name,
                representing: None,
                handicap: Some(&handicap),
                flag: None,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            each.add_player(id, &details, by, at)
        })
        .await;
}

// As the read models are before they are made again after an upgrade, which no event of the
// scenario's can make.
/// Empties the slug kept of the player `name` of `tournament`, writing to the table directly.
///
/// # Panics
///
/// Where no player called `name` was made in `tournament`, or the scenario's database cannot be
/// made or reached, or does not take the change.
#[given(expr = "the slug of the player {string} of {string} is no longer kept")]
async fn player_slug_not_kept(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.player_made(&name, &tournament);
    let standing = world.standing().await;
    sqlx::query("update tournament_players set slug = null where player_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

/// Reads back the players of the competition `competition` of `tournament`, as its page asks for
/// them, keeping how the reading failed.
///
/// # Panics
///
/// Where no competition called `competition` was added to `tournament`, or the scenario's database
/// cannot be made or reached.
#[when(expr = "the players of {string} of {string} are read back for its page")]
async fn players_read_back(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let players = standing
        .unit_of_work
        .in_transaction(|| async { pages.players_of(id.value()).await })
        .await
        .map_err(|failure| failure.to_string());
    world.of_pages.players = Some(players);
}

/// Checks the players read for the page are those `said` names, in that order.
///
/// # Panics
///
/// Where no players were asked for, or reading them failed, or where they are any others, or in
/// another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players of the page are (.+)$")]
fn the_players_of_the_page_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .the_players_of_the_page()
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the players of the page could not be read.
///
/// # Panics
///
/// Where no players were asked for, or they were read.
#[then(expr = "the players of the page cannot be read")]
fn the_players_cannot_be_read(world: &mut HeldTournaments) {
    let read = world
        .of_pages
        .players
        .as_ref()
        .expect("No players were asked for.");
    assert!(read.is_err(), "{read:?}");
}

/// Checks the player `name` of the page has the handicap `handicap`.
///
/// # Panics
///
/// Where no player called `name` was read for the page, or as
/// `HeldTournaments::the_players_of_the_page` says: no players were asked for, or reading them
/// failed; or where they have another handicap, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the page has the handicap {string}")]
fn player_of_the_page_handicap(world: &mut HeldTournaments, name: String, handicap: String) {
    assert_eq!(world.the_player_of_the_page(&name).handicap, Some(handicap));
}

/// Checks the player `name` of the page has no handicap.
///
/// # Panics
///
/// Where no player called `name` was read for the page, or as
/// `HeldTournaments::the_players_of_the_page` says: no players were asked for, or reading them
/// failed; or where they have one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the page has no handicap")]
fn player_of_the_page_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_player_of_the_page(&name).handicap, None);
}

/// Checks no players were read for the page.
///
/// # Panics
///
/// Where no players were asked for, or reading them failed, or where a player was read.
#[then(expr = "no players are read for the page")]
fn the_page_has_no_players(world: &mut HeldTournaments) {
    assert_eq!(world.the_players_of_the_page(), Vec::new());
}

/// Checks the player `name` of the page has the slug `slug`.
///
/// # Panics
///
/// Where no player called `name` was read for the page, or as
/// `HeldTournaments::the_players_of_the_page` says: no players were asked for, or reading them
/// failed; or where they have another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the page has the slug {string}")]
fn player_of_the_page_has_the_slug(world: &mut HeldTournaments, name: String, slug: String) {
    assert_eq!(world.the_player_of_the_page(&name).slug, slug);
}

/// Checks the player `name` of the page is withdrawn.
///
/// # Panics
///
/// Where no player called `name` was read for the page, or as
/// `HeldTournaments::the_players_of_the_page` says: no players were asked for, or reading them
/// failed; or where they are not withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the page is withdrawn")]
fn player_of_the_page_withdrawn(world: &mut HeldTournaments, name: String) {
    assert!(world.the_player_of_the_page(&name).withdrawn);
}

/// Checks the player `name` of the page is not withdrawn.
///
/// # Panics
///
/// Where no player called `name` was read for the page, or as
/// `HeldTournaments::the_players_of_the_page` says: no players were asked for, or reading them
/// failed; or where they are withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the page is not withdrawn")]
fn player_of_the_page_not_withdrawn(world: &mut HeldTournaments, name: String) {
    assert!(!world.the_player_of_the_page(&name).withdrawn);
}
