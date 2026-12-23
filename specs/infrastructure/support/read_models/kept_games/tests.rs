//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: a test
//! and its games.

use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::TestDetails;
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use cucumber::given;

use crate::held_tournaments::HeldTournaments;

use super::THE_TEST;

/// Each team known by the first three letters of its name, and the test expected to have 10
/// matches, each the best of 1, played on the tournament's days.
///
/// # Panics
///
/// As `test_between` does: where no tournament called `tournament` was created, it cannot be read
/// back or refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to_at` says.
#[given(expr = "a test between {string} and {string} is made in {string}")]
async fn test_made(world: &mut HeldTournaments, first: String, second: String, tournament: String) {
    let short_names = [&first, &second].map(|name| name.chars().take(3).collect::<String>());
    let teams = [
        (first.as_str(), short_names[0].as_str()),
        (second.as_str(), short_names[1].as_str()),
    ];
    test_between(world, THE_TEST, &tournament, teams).await;
}

/// A test remembered as `name`, between two teams made for it, each with its name and its short
/// name, expected to have 10 matches, each the best of 1, played on the tournament's days.
///
/// # Panics
///
/// As `done_to` does: where no tournament called `tournament` was created, it refuses the teams or
/// the test, or the read models do not take what it records. Otherwise never in practice: only
/// where `Tournament::add_team`, `Tournament::add_test`, `Tournament::finishes` or
/// `Tournament::starts` does, and each says why it does not.
pub(super) async fn test_between(
    world: &mut HeldTournaments,
    name: &str,
    tournament: &str,
    teams: [(&str, &str); 2],
) {
    let id = world.competition_remembered(name, tournament);
    let ids = [TeamId::mint(), TeamId::mint()];
    world
        .done_to(tournament, |each, by, at| {
            for (team, (name, short_name)) in ids.iter().zip(teams) {
                let details = TeamDetails {
                    name,
                    short_name,
                    flag: None,
                };
                each.add_team(team, &details, by, at)?;
            }
            let details = TestDetails {
                first_team: &ids[0],
                second_team: &ids[1],
                starts: each.starts(),
                finishes: each.finishes(),
                expected_matches: ExpectedMatches::new(10.0).expect("matches"),
                best_of: BestOf::new(1.0).expect("a best of"),
                group: None,
                rules: None,
            };
            each.add_test(&id, &details, by, at)
        })
        .await;
}

/// The first for the first team of the tournament and the second for its second. A test's games
/// name a team's player by their own id, since nobody is entered in a test.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Otherwise never in practice: only where `Tournament::add_team_player` does, and it says why it
/// does not.
#[given(expr = "the team players {string} and {string} play in the test of {string}")]
async fn team_players_play(
    world: &mut HeldTournaments,
    first: String,
    second: String,
    tournament: String,
) {
    let players = [TeamPlayerId::mint(), TeamPlayerId::mint()];
    for (id, name) in players.iter().zip([&first, &second]) {
        world.games.entries.push((
            format!("{name} in {THE_TEST} of {tournament}"),
            CompetitionPlayerId::from(id),
        ));
    }
    world
        .done_to(&tournament, |each, by, at| {
            let teams: Vec<TeamId> = each
                .teams()
                .into_iter()
                .map(|team| team.id().clone())
                .collect();
            for ((team, id), name) in teams.iter().zip(&players).zip([&first, &second]) {
                let details = TeamPlayerDetails {
                    name,
                    world_ranking_name: None,
                    world_ranking_player_id: None,
                };
                each.add_team_player(team, id, &details, by, at)?;
            }
            Ok(())
        })
        .await;
}

/// Adds a game known as `label` to the test of `tournament`, won by `winner` against `loser` with
/// those scores.
///
/// # Panics
///
/// Where either player does not play in the test, or a score is not one the tournament's website
/// reads; or where no test was made in `tournament`, or it refuses the game, or the read models do
/// not take what it records, as `HeldTournaments::done_to_competition_at` says. Where `game_added`
/// does, as it says.
#[given(
    regex = r#"^"([^"]*)" beat "([^"]*)" (\S+) to (\S+) in the test of "([^"]*)" as "([^"]*)"$"#
)]
async fn beat_in_the_test(
    world: &mut HeldTournaments,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    tournament: String,
    label: String,
) {
    world
        .game_added(
            (&winner, &loser),
            (&winner_score, &loser_score),
            THE_TEST,
            &tournament,
            &label,
        )
        .await;
}

/// Moves the game known as `label` in the test of `tournament` up a place.
///
/// # Panics
///
/// Where no game known as `label` was added to the test; or where no test was made in `tournament`,
/// or it refuses the move, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `game_moved` does, as it says.
#[given(expr = "the game {string} in the test of {string} is moved up")]
async fn game_moved_up(world: &mut HeldTournaments, label: String, tournament: String) {
    world.game_moved(&label, &tournament, Direction::Up).await;
}

/// Moves the game known as `label` in the test of `tournament` down a place.
///
/// # Panics
///
/// Where no game known as `label` was added to the test; or where no test was made in `tournament`,
/// or it refuses the move, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `game_moved` does, as it says.
#[given(expr = "the game {string} in the test of {string} is moved down")]
async fn game_moved_down(world: &mut HeldTournaments, label: String, tournament: String) {
    world.game_moved(&label, &tournament, Direction::Down).await;
}
