//! The steps of asking the application's games, in `support/ports/tournaments/asking_games.rs`:
//! what was done to the competition: who was entered, and its games played, corrected, withdrawn,
//! archived and moved.

use crate::accounts::Accounts;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::ScoringFraction;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionPlayerId, CompetitionType, GameId,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::given;

use super::competitor_called;

/// Enters the tournament's player `name` in the competition looked at.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the tournament looked at has no manager, the
/// domain refuses to enter them, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::enter_player` does, and it says why it does not.
#[given(expr = "{string} is entered in the competition")]
pub(super) async fn entered(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = tournament
                .players()
                .into_iter()
                .find(|player| player.name().as_str() == name)
                .unwrap_or_else(|| panic!("The tournament has no player called {name}."));
            #[expect(
                clippy::cast_precision_loss,
                reason = "a player's order is a small count, which a float holds exactly"
            )]
            competition
                .enter_player(
                    &CompetitionPlayerId::mint(),
                    player.id(),
                    player.order() as f64,
                    told,
                    &by,
                    at,
                )
                .expect("entered");
        })
        .await;
}

/// Enters a bye in the competition looked at.
///
/// # Panics
///
/// Where the tournament looked at has no manager, the domain refuses to enter it, or the
/// competition could not be changed, as `Accounts::change_the_competition` says. Otherwise never in
/// practice: only where `Competition::enter_bye` does, and it says why it does not.
#[given(expr = "a bye is entered in the competition")]
async fn bye_entered(world: &mut Accounts) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, _| {
            competition.enter_bye(told, &by, at).expect("entered");
        })
        .await;
}

/// Won 26 to 17, as nothing here turns on the scores.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// the tournament looked at has no manager, the domain refuses to add the game, or the competition
/// could not be changed, as `Accounts::change_the_competition` says. Otherwise never in practice:
/// only where `Competition::add_game` does, and it says why it does not.
#[given(expr = "{string} has beaten {string} in the competition")]
pub(super) async fn has_beaten(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    let id = GameId::mint();
    let game = id.clone();
    world
        .change_the_competition(|competition, told, at, tournament| {
            let winner = competitor_called(tournament, competition, told, &winner);
            let loser = competitor_called(tournament, competition, told, &loser);
            competition
                .add_game(
                    &game,
                    &winner,
                    &loser,
                    &(
                        Score::kept("26", false).expect("a score"),
                        Score::kept("17", false).expect("a score"),
                    ),
                    told,
                    false,
                    &by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.last_game = Some(id);
}

/// Withdraws `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// withdraw them, or the competition could not be changed, as `Accounts::change_the_competition`
/// says. Otherwise never in practice: only where `Competition::withdraw_player` does, and it says
/// why it does not.
#[given(expr = "{string} has withdrawn from the competition")]
async fn has_withdrawn(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .withdraw_player(&player, told, &by, at)
                .expect("withdrawn");
        })
        .await;
}

/// Moves `name` down in the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to move
/// them, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::move_player` does, and it says why it does
/// not.
#[given(expr = "{string} is moved down in the competition")]
async fn moved_down(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .move_player(&player, Direction::Down, told, &by, at)
                .expect("moved");
        })
        .await;
}

/// Archives the game added last.
///
/// # Panics
///
/// Where no game has been added, the tournament looked at has no manager, the domain refuses to
/// archive it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::archive_game` does, and it says why it
/// does not.
#[given(expr = "the last game is archived")]
async fn last_game_archived(world: &mut Accounts) {
    let by = world.first_manager().await;
    let game = world
        .tournaments
        .last_game
        .clone()
        .expect("No game has been added.");
    world
        .change_the_competition(|competition, told, at, _| {
            competition
                .archive_game(&game, told, &by, at)
                .expect("archived");
        })
        .await;
}

/// Restores the game added last.
///
/// # Panics
///
/// Where no game has been added, the tournament looked at has no manager, the domain refuses to
/// restore it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::restore_game` does, and it says why it
/// does not.
#[given(expr = "the last game is restored")]
async fn last_game_restored(world: &mut Accounts) {
    let by = world.first_manager().await;
    let game = world
        .tournaments
        .last_game
        .clone()
        .expect("No game has been added.");
    world
        .change_the_competition(|competition, told, at, _| {
            competition
                .restore_game(&game, told, &by, at)
                .expect("restored");
        })
        .await;
}

// Drawn where the scores are equal: whether the competition allows a drawn game is the operation's
// to ask, and nothing here turns on it. Each score as it would be typed, as "26tp", neither marked.
/// Adds a game of `winner` beating `loser` by the scores given.
///
/// # Panics
///
/// Where either score is not one a game keeps, or the game could not be added, as `play` says.
#[given(expr = "{string} has beaten {string} {word} to {word} in the competition")]
async fn has_beaten_by(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    play(world, winner, loser, scores_of(&winner_score, &loser_score)).await;
}

// Each side's scoring fraction kept as an Advantage game keeps it, as the percentage its hoops and
// target make, neither declared the winner's.
/// Adds a game of `winner` beating `loser` by the scoring fractions given.
///
/// # Panics
///
/// Where either is not a scoring fraction, or the game could not be added, as `play` says.
#[given(expr = "{string} has beaten {string} {int} of {int} to {int} of {int} in the competition")]
async fn has_beaten_by_fractions(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_hoops: u32,
    winner_target: u32,
    loser_hoops: u32,
    loser_target: u32,
) {
    let fraction = |hoops: u32, target: u32| {
        let fraction = ScoringFraction::new(f64::from(hoops), f64::from(target), false)
            .expect("a scoring fraction");
        Score::kept(&fraction.to_string(), false).expect("a score")
    };
    let scores = (
        fraction(winner_hoops, winner_target),
        fraction(loser_hoops, loser_target),
    );
    play(world, winner, loser, scores).await;
}

/// Adds a game of `winner` beating `loser` by `scores` to the competition looked at, and notes it
/// as the game added last.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// the tournament looked at has no manager, the domain refuses to add the game, or the competition
/// could not be changed, as `Accounts::change_the_competition` says. Otherwise never in practice:
/// only where `Competition::add_game` does, and it says why it does not.
async fn play(world: &mut Accounts, winner: String, loser: String, scores: (Score, Score)) {
    let by = world.first_manager().await;
    let id = GameId::mint();
    let game = id.clone();
    world
        .change_the_competition(|competition, told, at, tournament| {
            let winner = competitor_called(tournament, competition, told, &winner);
            let loser = competitor_called(tournament, competition, told, &loser);
            competition
                .add_game(&game, &winner, &loser, &scores, told, true, &by, at)
                .expect("added");
        })
        .await;
    world.tournaments.last_game = Some(id);
}

/// Corrects the score of the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to correct it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::correct_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been corrected to {int} to {int}")]
async fn corrected(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: u32,
    loser_score: u32,
) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .correct_game(
                    &game,
                    &scores_of(&winner_score.to_string(), &loser_score.to_string()),
                    None,
                    told,
                    true,
                    &by,
                    at,
                )
                .expect("corrected");
        })
        .await;
}

/// Withdraws the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to withdraw it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::withdraw_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been withdrawn")]
async fn game_withdrawn(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .withdraw_game(&game, told, &by, at)
                .expect("withdrawn");
        })
        .await;
}

/// Archives the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to archive it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::archive_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been archived")]
async fn game_archived(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .archive_game(&game, told, &by, at)
                .expect("archived");
        })
        .await;
}

/// Reverses the withdrawal of `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// reverse it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::reverse_withdrawal` does, and it says why
/// it does not.
#[given(expr = "the withdrawal of {string} from the competition has been reversed")]
async fn withdrawal_reversed(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .reverse_withdrawal(&player, told, &by, at)
                .expect("reversed");
        })
        .await;
}

/// Removes `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// remove them, or the competition could not be changed, as `Accounts::change_the_competition`
/// says. Otherwise never in practice: only where `Competition::remove_player` does, and it says why
/// it does not.
#[given(expr = "{string} has been removed from the competition")]
async fn removed(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .remove_player(&player, told, &by, at)
                .expect("removed");
        })
        .await;
}

/// Moves `name` up or down in the competition looked at.
///
/// # Panics
///
/// Where `direction` is neither up nor down, `name` is neither the tournament's player entered in
/// the competition nor, in a test, a player of one of its teams, the tournament looked at has no
/// manager, the domain refuses to move them, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::move_player` does, and it says why it does not.
#[given(expr = "{string} has been moved {word} in the competition")]
pub(super) async fn moved(world: &mut Accounts, name: String, direction: String) {
    let by = world.first_manager().await;
    let direction = match direction.as_str() {
        "up" => Direction::Up,
        "down" => Direction::Down,
        other => panic!("{other} is no way to move."),
    };
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .move_player(&player, direction, told, &by, at)
                .expect("moved");
        })
        .await;
}

/// One count carried forward, and nothing of the rest.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// change it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::change_carry_forward` does, and it says
/// why it does not.
#[given(
    regex = r#"^"([^"]*)" has been given a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+)$"#
)]
async fn carried_forward(world: &mut Accounts, name: String, what: String, count: i32) {
    let by = world.first_manager().await;
    let count = Some(f64::from(count));
    let mut counts = CarryForwardCounts::default();
    match what.as_str() {
        "match wins" => counts.match_wins = count,
        "match losses" => counts.match_losses = count,
        "game wins" => counts.game_wins = count,
        "game losses" => counts.game_losses = count,
        "hoops for" => counts.hoops_for = count,
        "hoops against" => counts.hoops_against = count,
        "net SF%" => counts.net_sf = count,
        other => panic!("{other} is not a count a carry forward has"),
    }
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .change_carry_forward(&player, counts, told, &by, at)
                .expect("carried forward");
        })
        .await;
}

/// Each score as it would be typed, neither marked.
///
/// # Panics
///
/// Where either is not a score a game keeps.
fn scores_of(winner: &str, loser: &str) -> (Score, Score) {
    (
        Score::kept(winner, false).expect("a score"),
        Score::kept(loser, false).expect("a score"),
    )
}

/// The game in use in which `winner` beat `loser`.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// or no game in use is of `winner` beating `loser`.
fn game_between(
    tournament: &Tournament,
    competition: &Competition,
    told: &CompetitionType,
    winner: &str,
    loser: &str,
) -> GameId {
    let winner = competitor_called(tournament, competition, told, winner);
    let loser = competitor_called(tournament, competition, told, loser);
    competition
        .games()
        .iter()
        .find(|game| !game.archived() && *game.winner() == winner && *game.loser() == loser)
        .map(|game| game.id().clone())
        .expect("No such game has been added.")
}
