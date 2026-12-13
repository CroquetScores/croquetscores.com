//! The steps of `competition.steps.rs` that say what kind of competition it is, as the tournament
//! tells it: a Swiss, a block, a knockout or a test, and what the tournament allows its games.

use std::iter;

use croquetscores_domain::tournaments::competition::{CompetitionType, TestPlayer};
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use cucumber::given;

use super::Competitions;

#[given("the competition is a Swiss")]
fn the_competition_is_a_swiss(world: &mut Competitions) {
    world.told = Some(CompetitionType::Swiss);
}

/// Makes the competition a knockout of `places` places, each round the best of `best`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few or does not halve down
/// to one, or `best` is even.
#[given(regex = r"^the competition is a knockout of (\d+) places, each round the best of (\d+)$")]
#[given(regex = r"^a knockout draw of (\d+) places, each round the best of (\d+)$")]
fn the_competition_is_a_knockout(world: &mut Competitions, places: u64, best: u64) {
    world.told = Some(knockout(
        places,
        iter::repeat_n(best, rounds_of(places)),
        false,
    ));
}

/// Makes the competition a knockout of `places` places, its first round the best of `first` and its
/// second the best of `second`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few, does not halve down to
/// one or does not have two rounds, or `first` or `second` is even.
#[given(
    regex = r"^the competition is a knockout of (\d+) places, its first round the best of (\d+) and its second the best of (\d+)$"
)]
fn the_competition_is_a_knockout_with_two_rounds(
    world: &mut Competitions,
    places: u64,
    first: u64,
    second: u64,
) {
    world.told = Some(knockout(places, [first, second], false));
}

/// Makes the competition a losers knockout of `places` places, each round the best of `best`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few or does not halve down
/// to one, or `best` is even.
#[given(
    regex = r"^the competition is a losers knockout of (\d+) places, each round the best of (\d+)$"
)]
fn the_competition_is_a_losers_knockout(world: &mut Competitions, places: u64, best: u64) {
    world.told = Some(knockout(
        places,
        iter::repeat_n(best, rounds_of(places)),
        true,
    ));
}

// The draw is handed its places and rounds as the request carries them, as floats.
/// A knockout of `places` places, each of its rounds the best of the games given for it, and
/// whether it takes its players as the losers of another knockout's rounds.
///
/// # Panics
///
/// Where the draw is refused: where `places` is too few, does not halve down to one or does not
/// have as many rounds as `bests` gives, or a round is the best of an even number of games.
#[expect(
    clippy::cast_precision_loss,
    reason = "a knockout's places and games a round is the best of are few, which a float holds exactly"
)]
fn knockout(places: u64, bests: impl IntoIterator<Item = u64>, losers: bool) -> CompetitionType {
    let rounds: Vec<f64> = bests.into_iter().map(|best| best as f64).collect();
    CompetitionType::Knockout {
        draw: KnockoutDraw::new(places as f64, &rounds).expect("a knockout draw"),
        losers,
    }
}

/// The rounds a knockout of `places` places has: each halves the places still to play for.
fn rounds_of(places: u64) -> usize {
    places.trailing_zeros() as usize
}

#[given(
    regex = r"^the competition is a block, each match the best of (\d+), played in (\d+) rounds$"
)]
fn the_competition_is_a_block_in_rounds(world: &mut Competitions, best_of: u64, rounds: u64) {
    world.told = Some(CompetitionType::Block { best_of, rounds });
}

#[given(regex = r"^the competition is a block, each match the best of (\d+)$")]
fn the_competition_is_a_block(world: &mut Competitions, best_of: u64) {
    world.told = Some(CompetitionType::Block { best_of, rounds: 1 });
}

#[given("drawn games are allowed")]
fn drawn_games_are_allowed(world: &mut Competitions) {
    world.draws_allowed = true;
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^a test between the teams "([^"]*)" and "([^"]*)"$"#)]
fn a_test_between_the_teams(world: &mut Competitions, first: String, second: String) {
    let first_team = world.team_named(&first);
    let second_team = world.team_named(&second);
    world.told = Some(CompetitionType::Test {
        first_team,
        second_team,
        best_of: 1,
        expected_matches: 21,
        players: Vec::new(),
    });
}

/// Makes the test one between the teams called `first` and `second`.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the test is now between the teams "([^"]*)" and "([^"]*)"$"#)]
fn the_test_is_now_between_the_teams(world: &mut Competitions, first: String, second: String) {
    let first_team = world.team_named(&first);
    let second_team = world.team_named(&second);
    world.change_test(|test| {
        if let CompetitionType::Test {
            first_team: first,
            second_team: second,
            ..
        } = test
        {
            *first = first_team;
            *second = second_team;
        }
    });
}

/// Has the test expect `count` matches.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r"^the test is expected to have (\d+) match(?:es)?$")]
fn the_test_is_expected_to_have(world: &mut Competitions, count: u64) {
    world.change_test(|test| {
        if let CompetitionType::Test {
            expected_matches, ..
        } = test
        {
            *expected_matches = count;
        }
    });
}

/// Makes each of the test's matches the best of `games` games.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r"^the test's matches are each the best of (\d+)$")]
fn the_tests_matches_are_each_the_best_of(world: &mut Competitions, games: u64) {
    world.change_test(|test| {
        if let CompetitionType::Test { best_of, .. } = test {
            *best_of = games;
        }
    });
}

/// Has the team player called `name` archived from their team in the test.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^"([^"]*)" is archived from "(?:[^"]*)"$"#)]
fn is_archived_from(world: &mut Competitions, name: String) {
    let id = world.team_player_id(&name);
    world.change_test(|test| {
        if let CompetitionType::Test { players, .. } = test {
            for player in players.iter_mut().filter(|player| player.id == id) {
                player.archived = true;
            }
        }
    });
}

// A test's players are its teams' players, which are not held here; one who plays for a team is
// entered in the competition so that a game can be between them.
/// Has the team player called `name` play for the team called `team` in the test.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^"([^"]*)" plays for "([^"]*)"$"#)]
fn plays_for(world: &mut Competitions, name: String, team: String) {
    let id = world.team_player_id(&name);
    let team = world.team_named(&team);
    world.change_test(|test| {
        if let CompetitionType::Test { players, .. } = test {
            players.retain(|player| player.id != id);
            players.push(TestPlayer {
                id: id.clone(),
                team: team.clone(),
                archived: false,
            });
        }
    });
}
