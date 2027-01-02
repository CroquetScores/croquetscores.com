//! The steps of asking the application's games, in `support/ports/tournaments/asking_games.rs`:
//! what was done to the tournament: its players, blocks, knockouts, teams and tests.

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, KnockoutRoundsPlayed, TestDetails, TestPlayed,
};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::tournaments::value_objects::world_ranking_name::WorldRankingName;
use cucumber::given;
use std::str::FromStr;

use super::tournament_player_called;

/// Adds the player `name` to the tournament looked at.
///
/// # Panics
///
/// Where the domain refuses to add them, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_player` does, and it says why it does not.
#[given(expr = "the tournament has the player {string}")]
async fn has_the_player(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TournamentPlayerDetails {
                name: &name,
                representing: None,
                handicap: None,
                flag: None,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            tournament
                .add_player(TournamentPlayerId::mint(), &details, by, at)
                .expect("added");
        })
        .await;
}

/// Moves the tournament's player `name` up.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to move them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::move_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} is moved up")]
async fn player_moved_up(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .move_player(&player, Direction::Up, by, at)
                .expect("moved");
        })
        .await;
}

/// Archives the tournament's player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to archive them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::archive_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been archived")]
async fn player_archived(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .archive_player(&player, false, by, at)
                .expect("archived");
        })
        .await;
}

/// Restores the tournament's player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to restore them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::restore_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been restored")]
async fn player_restored(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .restore_player(&player, by, at)
                .expect("restored");
        })
        .await;
}

/// Renamed and nothing else: what else they are is kept as it was.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to rename them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::update_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been renamed {string}")]
async fn player_renamed(world: &mut Accounts, name: String, renamed: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let id = tournament_player_called(tournament, &name);
            let player = tournament
                .players()
                .into_iter()
                .find(|player| *player.id() == id)
                .cloned()
                .expect("a player");
            let details = TournamentPlayerDetails {
                name: &renamed,
                representing: player.representing(),
                handicap: player.handicap(),
                flag: player.flag().map(Flag::name),
                world_ranking_name: player.world_ranking_name().map(WorldRankingName::as_str),
                world_ranking_player_id: None,
            };
            tournament
                .update_player(&id, &details, by, at)
                .expect("renamed");
        })
        .await;
}

// Each match the best of 1, played once: what the games are asked turns on whether a game was
// played, and not on how a block counts them.
/// Adds the block `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where `name` is not a competition's name, the domain refuses to add it, or the tournament could
/// not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only
/// where `CompetitionName::new` or `Tournament::add_block` does, and each says why it does not.
#[given(expr = "the tournament has the block {string}")]
pub(super) async fn has_the_block(world: &mut Accounts, name: String) {
    let id = CompetitionId::mint();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .add_block(
                    &id,
                    &CompetitionName::new(&name).expect("a name"),
                    BestOf::new(1.0).expect("a best-of"),
                    Rounds::new(1.0).expect("rounds"),
                    None,
                    Some(TieBreak::from_str("who-beat-who").expect("a tie-break")),
                    by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

// Of four places, each round the best of 1, which the questions about changing its draw are asked
// against.
/// Adds the knockout `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where `name` is not a competition's name, the domain refuses to add it, or the tournament could
/// not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only
/// where `CompetitionName::new` or `Tournament::add_knockout` does, and each says why it does not.
#[given(expr = "the tournament has the knockout {string}")]
async fn has_the_knockout(world: &mut Accounts, name: String) {
    let id = CompetitionId::mint();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .add_knockout(
                    &id,
                    &CompetitionName::new(&name).expect("a name"),
                    &KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("a draw"),
                    None,
                    by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

// Changed as its manager would change it before it has any game, so nothing it is asked turns on
// what has been played.
/// Makes the `ordinal` round of the knockout looked at the best of `games`.
///
/// # Panics
///
/// Where the scenario looks at no competition, the tournament has no such competition, it is not a
/// knockout, `ordinal` is not a round a scenario says or the knockout has no such round, `games`
/// makes no draw, the domain refuses to update it, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::update_knockout` does, and it says why it does not.
#[given(expr = "the competition's {word} round is made the best of {int}")]
async fn round_made_the_best_of(world: &mut Accounts, ordinal: String, games: u32) {
    let id = world.competition_looked_at();
    world
        .change_the_tournament(|tournament, by, at| {
            let found = tournament
                .competitions()
                .into_iter()
                .find(|each| each.reference.id() == &id)
                .expect("The tournament has no such competition.");
            let CompetitionShape::Knockout { draw, .. } = &found.shape else {
                panic!("The competition is not a knockout.");
            };
            #[expect(
                clippy::cast_precision_loss,
                reason = "a count of games is small, which a float holds exactly"
            )]
            let mut rounds: Vec<f64> = draw
                .rounds()
                .iter()
                .map(|each| each.count() as f64)
                .collect();
            rounds[round_index(&ordinal)] = f64::from(games);
            #[expect(
                clippy::cast_precision_loss,
                reason = "a draw's places are a small count, which a float holds exactly"
            )]
            let draw = KnockoutDraw::new(draw.places() as f64, &rounds).expect("a draw");
            let name = found.reference.name().clone();
            tournament
                .update_knockout(
                    &id,
                    &name,
                    &draw,
                    false,
                    &KnockoutRoundsPlayed::default(),
                    false,
                    None,
                    by,
                    at,
                )
                .expect("updated");
        })
        .await;
}

// Known by the first three letters of its name, since a team must have a short name and nothing
// here asks for it.
/// Adds the team `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where the domain refuses to add it, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_team` does, and it says why it does not.
#[given(expr = "the tournament has the team {string}")]
async fn has_the_team(world: &mut Accounts, name: String) {
    let id = TeamId::mint();
    let short_name = name.chars().take(3).collect::<String>().to_uppercase();
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TeamDetails {
                name: &name,
                short_name: &short_name,
                flag: None,
            };
            tournament.add_team(&id, &details, by, at).expect("added");
        })
        .await;
    world.tournaments.team_looking = Some(id);
}

/// Adds the player `name` to the team looked at.
///
/// # Panics
///
/// Where the scenario looks at no team, the domain refuses to add them, or the tournament could not
/// be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_team_player` does, and it says why it does not.
#[given(expr = "the team has the player {string}")]
async fn the_team_has_the_player(world: &mut Accounts, name: String) {
    let team = world
        .tournaments
        .team_looking
        .clone()
        .expect("The scenario looks at no team.");
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TeamPlayerDetails {
                name: &name,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            tournament
                .add_team_player(&team, &TeamPlayerId::mint(), &details, by, at)
                .expect("added");
        })
        .await;
}

#[given(expr = "the test is to be expected to have {int} matches")]
pub(super) fn expected_matches(world: &mut Accounts, count: u32) {
    world.tournaments.test_expected_matches = Some(f64::from(count));
}

#[given(expr = "the test's matches are to be each the best of {int}")]
fn test_best_of(world: &mut Accounts, games: u32) {
    world.tournaments.test_best_of = Some(f64::from(games));
}

// Between its first two teams, played on the tournament's first day, expected to have 1 match each
// the best of 1 unless the scenario said otherwise.
/// Adds a test between the first two teams of the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where the tournament has fewer than two teams, the expected matches or the best-of the scenario
/// said are not ones a test may have, the domain refuses to add it, or the tournament could not be
/// changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_test` or `Tournament::starts` does, and each says why it does not.
#[given(expr = "the tournament has a test between its teams")]
async fn has_a_test(world: &mut Accounts) {
    let id = CompetitionId::mint();
    let expected = world.tournaments.test_expected_matches.unwrap_or(1.0);
    let best_of = world.tournaments.test_best_of.unwrap_or(1.0);
    world
        .change_the_tournament(|tournament, by, at| {
            let teams: Vec<TeamId> = tournament
                .teams()
                .into_iter()
                .map(|team| team.id().clone())
                .collect();
            let details = TestDetails {
                first_team: &teams[0],
                second_team: &teams[1],
                starts: tournament.starts(),
                finishes: tournament.starts(),
                expected_matches: ExpectedMatches::new(expected).expect("expected matches"),
                best_of: BestOf::new(best_of).expect("a best-of"),
                group: None,
                rules: None,
            };
            tournament.add_test(&id, &details, by, at).expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

/// Archives the competition looked at.
///
/// # Panics
///
/// Where the scenario looks at no competition, the domain refuses to archive it, or the tournament
/// could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice:
/// only where `Tournament::archive_competition` does, and it says why it does not.
#[given(expr = "the competition is archived")]
async fn competition_archived(world: &mut Accounts) {
    let id = world.competition_looked_at();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .archive_competition(&id, &TestPlayed::default(), by, at)
                .expect("archived");
        })
        .await;
}

/// Looks at the tournament the scenario created as `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tournament asked about is the one called {string}")]
fn asked_about_called(world: &mut Accounts, name: String) {
    world.tournaments.looking = Some(world.tournament_named(&name));
}

/// Looks at the competition `name` of the tournament looked at.
///
/// # Panics
///
/// Where the tournament has no competition called `name`, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[given(expr = "the competition looked at is {string}")]
async fn the_competition_looked_at_is(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let id = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
        .reference
        .id()
        .clone();
    world.tournaments.competition_looking = Some(id);
}
