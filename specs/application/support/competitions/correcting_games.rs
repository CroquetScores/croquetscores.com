//! The steps of correcting a game's score, over the world of the application's features about
//! accounts and tournaments: correctings sent through the mediator the application's tournaments
//! are stood up in, of the game the scenario names, in the competition it names, in the tournament
//! it asks about, to the scores or the hoops and targets it typed, and to the players it names
//! where it names any, less any part it said to leave out. What is typed, the parts left out, the
//! players a request names, and the games the competition has, are adding a game's, in
//! `support/competitions/adding_games.rs`, and the game it names is `game_requests.rs`'s; the
//! competition a request asks about is found as correcting a competition finds it, in
//! `support/competitions/updating_competitions.rs`; and what the competition recorded before is
//! counted as `competition_requests.rs` counts it. Included by the steps of each feature that
//! corrects a game.
use croquetscores_application::operations::competitions::add_game::GameRequest;
use croquetscores_application::operations::competitions::correct_game::CorrectGame;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_games::{Side, Typing, leave_out, scores_typed};
use crate::game_requests::GameAsked;

impl Accounts {
    /// Sent with what the scenario typed, and the players it named where it named any, less what
    /// it said to leave out, which is then forgotten so that the next correcting says its own.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, the application's
    /// tournaments are not stood up or cannot be read, or
    /// the scenario said to leave out something that is not a part of a game; where the tournament
    /// is kept and has no competition called `competition`, no game `asked` in it, or a player
    /// named does not play it; or where sending the correcting panics, as `Mediator::send` says.
    async fn correct_the_game(
        &mut self,
        account: &str,
        competition: &str,
        asked: GameAsked<'_>,
        players: Option<(Side<'_>, Side<'_>)>,
        typing: Typing<'_>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        let (winner, loser) = match players {
            Some((winner, loser)) => (
                Some(self.game_player_written(competition, winner).await),
                Some(self.game_player_written(competition, loser).await),
            ),
            None => (None, None),
        };
        self.count_what_the_competition_recorded(competition).await;
        let mut corrected = GameRequest {
            winner,
            loser,
            scores: scores_typed(&typing),
        };
        for part in std::mem::take(&mut self.tournaments.game_parts_left_out) {
            leave_out(&mut corrected, &part);
        }
        let command = CorrectGame::new(
            account,
            &tournament,
            &written,
            &game,
            corrected,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// That the competition `competition` has no game in which `winner` beat `loser` with the
    /// scores `scores` as they are kept; both ways a scenario says a game's scores read alike.
    ///
    /// # Panics
    ///
    /// Where it has one, the scenario looks at no tournament, the application's tournaments are not
    /// stood up or cannot be read, the tournament has no competition called `competition`, or
    /// `winner` or `loser` does not play it. Where `competition_as_kept` does, as it says.
    async fn lacks_game_scored(
        &self,
        competition: &str,
        (winner, loser): (&str, &str),
        scores: (&str, &str),
    ) {
        let winner = self.game_player_called(competition, winner).await;
        let loser = self.game_player_called(competition, loser).await;
        let had = self
            .competition_as_kept(competition)
            .await
            .games()
            .iter()
            .any(|game| {
                game.winner() == &winner
                    && game.loser() == &loser
                    && game.winner_score().to_string() == scores.0
                    && game.loser_score().to_string() == scores.1
            });
        assert!(
            !had,
            "{competition} has the game of {} beating {}.",
            scores.0, scores.1
        );
    }
}

// Correcting -------------------------------------------------------------------------------------

/// Corrects, as the account at `address`, the game of `winner` beating `loser` to the scores
/// typed.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) to (\S+)$"#
)]
async fn corrects(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            None,
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account taken hold of, the game of `winner` beating `loser` to the scores
/// typed.
///
/// # Panics
///
/// Where no account has been taken hold of, or correcting panics, as
/// `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to that account corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) to (\S+)$"#
)]
async fn that_account_corrects(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_held();
    world
        .correct_the_game(
            &account,
            &competition,
            GameAsked::Of(&winner, &loser),
            None,
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account written as `written`, the game of `winner` beating `loser` to the
/// scores typed.
///
/// # Panics
///
/// Where correcting panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) to (\S+)$"#
)]
async fn written_account_corrects(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
    winner_score: String,
    loser_score: String,
) {
    world
        .correct_the_game(
            &written,
            &competition,
            GameAsked::Of(&winner, &loser),
            None,
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account at `address`, the game of `winner` beating `loser` to one of
/// `new_winner` beating `new_loser` with the scores typed.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn corrects_to_players(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
    new_winner: String,
    new_loser: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            Some((Side::Named(&new_winner), Side::Named(&new_loser))),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account at `address`, the game of `winner` beating `loser` to one won by
/// the player written as `written`, with the scores typed.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to one won by the player written as "([^"]*)" (\S+) to (\S+)$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn corrects_to_written_winner(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
    written: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            Some((Side::Written(written), Side::Named(&loser))),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account at `address`, the Advantage game of `winner` beating `loser` to
/// the hoops and targets typed.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the Advantage game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) of (\S+) to (\S+) of (\S+)$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn corrects_advantage(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            None,
            Typing::Advantage([&winner_hoops, &winner_target, &loser_hoops, &loser_target]),
        )
        .await;
}

/// Corrects, as the account at `address`, a game `competition` does not have.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects a game "([^"]*)" does not have to (\S+) to (\S+)$"#
)]
async fn corrects_one_not_had(
    world: &mut Accounts,
    address: String,
    competition: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::NotHad,
            None,
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Corrects, as the account at `address`, the game written as `written`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or correcting
/// panics, as `Accounts::correct_the_game` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game written as "([^"]*)" in "([^"]*)" to (\S+) to (\S+)$"#
)]
async fn corrects_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
    winner_score: String,
    loser_score: String,
) {
    let account = world.account_id_for(&address);
    world
        .correct_the_game(
            account.value(),
            &competition,
            GameAsked::Written(written),
            None,
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

// Then -------------------------------------------------------------------------------------------

/// Checks `competition` does not have the game of `winner` beating `loser` with the scores
/// given.
///
/// # Panics
///
/// Where it has, or the game's players cannot be found, as `Accounts::lacks_game_scored` says.
#[then(
    regex = r#"^the competition "([^"]*)" does not have the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
async fn does_not_have_the_game(
    world: &mut Accounts,
    competition: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    world
        .lacks_game_scored(
            &competition,
            (&winner, &loser),
            (&winner_score, &loser_score),
        )
        .await;
}

/// Checks `competition` does not have the game of `winner` beating `loser` with the scores
/// kept as given.
///
/// # Panics
///
/// Where it has, or the game's players cannot be found, as `Accounts::lacks_game_scored` says.
#[then(
    expr = "the competition {string} does not have the game of {string} beating {string} kept as {string} to {string}"
)]
async fn does_not_have_the_game_kept_as(
    world: &mut Accounts,
    competition: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    world
        .lacks_game_scored(
            &competition,
            (&winner, &loser),
            (&winner_score, &loser_score),
        )
        .await;
}
