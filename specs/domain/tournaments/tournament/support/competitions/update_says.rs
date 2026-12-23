//! The steps of the tournament's features about its competitions, in `support/competitions.rs`: what
//! an update of a competition says.

use croquetscores_domain::events::Maybe;
use cucumber::given;

use super::{Tournaments, position_of};

use super::{hoops, rules_said};

#[given(expr = "the update calls the competition {string}")]
fn the_update_calls_the_competition(world: &mut Tournaments, name: String) {
    world.competition_update.name = Some(name);
}

#[given(expr = "the update makes the competition the best of {int}")]
fn the_update_makes_the_competition_the_best_of(world: &mut Tournaments, games: f64) {
    world.competition_update.best_of = Some(games);
}

#[given(expr = "the update makes the competition played in {int} rounds")]
fn the_update_makes_the_competition_played_in_rounds(world: &mut Tournaments, rounds: f64) {
    world.competition_update.rounds = Some(rounds);
}

#[given(expr = "the update makes the block go by the tie break {string}")]
fn the_update_makes_the_block_go_by_the_tie_break(world: &mut Tournaments, code: String) {
    world.competition_update.tie_break = Some(code);
}

#[given(regex = r"^the update makes the competition an? (block|knockout|Swiss)$")]
fn the_update_makes_the_competition_a(world: &mut Tournaments, kind: String) {
    world.competition_update.kind = Some(kind);
}

#[given("the update plays the competition under handicap")]
fn the_update_plays_the_competition_under_handicap(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).handicap = Some(true);
}

#[given("the update allows drawn results in the competition")]
fn the_update_allows_drawn_results_in_the_competition(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).draws_allowed = Some(true);
}

#[given("the update says the competition counts towards the world rankings")]
fn the_update_says_the_competition_counts_towards_the_world_rankings(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).world_rankings = Some(true);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the update says the competition is (not )?Advantage$")]
fn the_update_says_the_competition_is_advantage(world: &mut Tournaments, not: String) {
    rules_said(&mut world.competition_update).advantage = Some(not.is_empty());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the update says the competition has a maximum of (-?\d+(?:\.\d+)?) hoops$")]
fn the_update_says_the_competition_has_a_maximum_of_hoops(world: &mut Tournaments, most: String) {
    rules_said(&mut world.competition_update).maximum_hoops = Maybe::Value(hoops(&most));
}

#[given("the update moves a player who has games")]
fn the_update_moves_a_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = true;
}

#[given("the update moves no player who has games")]
fn the_update_moves_no_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = false;
}

#[given(expr = "the knockout {string} has games")]
fn the_knockout_has_games(world: &mut Tournaments, name: String) {
    world.competitions_with_games.insert(name);
}

#[given(expr = "the competition {string} has a game kept")]
fn the_competition_has_a_game_kept(world: &mut Tournaments, name: String) {
    world.competitions_with_games_kept.insert(name);
}

/// Says the knockout `name` has a decided match in its `ordinal` round.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout {string} has a decided match in its {word} round")]
fn the_knockout_has_a_decided_match_in_its_round(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
) {
    world
        .rounds_with_decided_match
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}

/// Says the knockout `name` has a game in its `ordinal` round.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout {string} has a game in its {word} round")]
fn the_knockout_has_a_game_in_its_round(world: &mut Tournaments, name: String, ordinal: String) {
    world
        .rounds_with_games
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}
