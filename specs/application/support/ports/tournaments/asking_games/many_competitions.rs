//! The steps of asking the application's games, in `support/ports/tournaments/asking_games.rs`:
//! many competitions given to a tournament at once, for the scenarios of a tournament that has
//! more of them than a scenario would name.

use crate::accounts::Accounts;
use cucumber::given;

use super::done_to_the_competition::{entered, has_beaten};
use super::done_to_the_tournament::has_the_block;

/// Adds `count` blocks to the tournament called `tournament`, enters `winner` and `loser` in each,
/// and has `winner` beat `loser` in it.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or as `has_the_block`, `entered` and
/// `has_beaten` do.
async fn a_game_in_each_of(
    world: &mut Accounts,
    count: usize,
    tournament: &str,
    winner: &str,
    loser: &str,
) {
    world.tournaments.looking = Some(world.tournament_named(tournament));
    for number in 1..=count {
        has_the_block(world, format!("More {number}")).await;
        entered(world, winner.to_owned()).await;
        entered(world, loser.to_owned()).await;
        has_beaten(world, winner.to_owned(), loser.to_owned()).await;
    }
}

/// Adds `count` blocks to the tournament called `tournament`, with a game between its first two
/// players in each.
///
/// # Panics
///
/// Where the tournament has fewer than two players, or as `a_game_in_each_of` does.
#[given(expr = "a game is played in each of {int} more blocks of {string}")]
async fn a_game_in_more_blocks(world: &mut Accounts, count: usize, tournament: String) {
    world.tournaments.looking = Some(world.tournament_named(&tournament));
    let players: Vec<String> = world
        .the_tournament()
        .await
        .players()
        .into_iter()
        .map(|player| player.name().as_str().to_owned())
        .collect();
    a_game_in_each_of(world, count, &tournament, &players[0], &players[1]).await;
}

/// Adds `count` blocks to the tournament called `tournament`, with a game `player` won against
/// another of its players in each.
///
/// # Panics
///
/// Where the tournament has nobody else to play, or as `a_game_in_each_of` does.
#[given(expr = "{string} plays a game in each of {int} more blocks of {string}")]
async fn plays_in_more_blocks(
    world: &mut Accounts,
    player: String,
    count: usize,
    tournament: String,
) {
    world.tournaments.looking = Some(world.tournament_named(&tournament));
    let other = world
        .the_tournament()
        .await
        .players()
        .into_iter()
        .map(|each| each.name().as_str().to_owned())
        .find(|name| *name != player)
        .expect("The tournament has nobody else to play.");
    a_game_in_each_of(world, count, &tournament, &player, &other).await;
}
