//! The steps of a tournament's teams, their players and its competitions, in
//! `support/read_models/in_tournaments.rs`: what is held of a team's
//! players.

use crate::held_tournaments::HeldTournaments;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use cucumber::{given, then, when};
use serde_json::{Value, json};

// A team's player as the table holds them: their name, the ids they are kept with in each sport,
// the world ranking player they are tied to, and the name the rankings know them by.
pub(super) type HeldTeamPlayer = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

// The ids a team's player is kept with, one for each sport, read from the table, since what an app
// is told does not say them.
/// Reads back the players of the team `team` of `tournament`, with the ids they are kept with.
///
/// # Panics
///
/// Where `tournament` has no team called `team`, or the scenario's database cannot be made or read.
#[when(expr = "the players of the team {string} of {string} are read back")]
async fn team_players_read_back(world: &mut HeldTournaments, team: String, tournament: String) {
    let id = world.the_team_made(&team, &tournament).id.clone();
    let standing = world.standing().await;
    let rows: Vec<HeldTeamPlayer> = sqlx::query_as(
        "select name, ac_world_ranking_id, gc_world_ranking_id, world_ranking_player_id,
                world_ranking_name
           from tournament_team_players
          where team_id = $1",
    )
    .bind(id.value())
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
    world.in_it.team_players_held = rows
        .into_iter()
        .map(|(name, ac, gc, tied, ranked)| {
            json!({"name": name, "ac": ac, "gc": gc, "tiedTo": tied, "worldRankingName": ranked})
        })
        .collect();
}

/// Anonymises the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or the tournament
/// refuses it or the read models do not take what it records, as `HeldTournaments::done_to` says.
#[given(expr = "the player {string} of the team {string} of {string} is anonymised")]
async fn team_player_anonymised(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.anonymise_team_player(&player.team_id, &player.id, by, at)
        })
        .await;
}

/// Checks the team's player the scenario called `name`, anonymised and so called by their id, is
/// held tied to no world ranking player.
///
/// # Panics
///
/// Where no team's player called `name` was added, they are not held by their anonymous name, or
/// they are held tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player who was {string} is held tied to no world ranking player")]
fn anonymised_team_player_held_tied_to_nobody(world: &mut HeldTournaments, name: String) {
    let player = world
        .in_it
        .team_players
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("No team's player called {name} was added."));
    let anonymous = anonymised_name_of(player.id.uuid());
    assert_eq!(world.held_team_player(&anonymous)["tiedTo"], Value::Null);
}

/// Checks the team's player `name` is held tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where the team's player is not held, or is held tied to another or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the team's player {string} is held tied to the world ranking player whose id is {string}"
)]
fn team_player_held_tied_to(world: &mut HeldTournaments, name: String, id: String) {
    assert_eq!(world.held_team_player(&name)["tiedTo"], json!(id));
}

/// Checks the team's player `name` is held with the world ranking name `ranked`.
///
/// # Panics
///
/// Where the team's player is not held, or is held with another world ranking name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player {string} is held with the world ranking name {string}")]
fn team_player_held_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    ranked: String,
) {
    assert_eq!(
        world.held_team_player(&name)["worldRankingName"],
        json!(ranked)
    );
}

/// Checks the team's player `name` is held as the golf croquet world ranking player numbered
/// `number`.
///
/// # Panics
///
/// Where the database cannot be reached or keeps no such world ranking player, as
/// `HeldTournaments::ranked_id` says, the team's player is not held, or is held as another player.
#[then(expr = "the team's player {string} is held as golf croquet player {int}")]
async fn team_player_held_as_golf_croquet(world: &mut HeldTournaments, name: String, number: i32) {
    let id = world
        .ranked_id("gc_world_ranking_players", "gc_world_ranking_id", number)
        .await;
    assert_eq!(world.held_team_player(&name)["gc"], json!(id));
}

/// Checks the team's player `name` is held as no association croquet world ranking player.
///
/// # Panics
///
/// Where the team's player is not held, or is held as one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player {string} is held as no association croquet player")]
fn team_player_held_as_no_association_croquet(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_team_player(&name)["ac"], Value::Null);
}
