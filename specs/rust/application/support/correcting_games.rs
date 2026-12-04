// The steps of correcting a game's score, over the world of the application's features about
// accounts and tournaments: correctings sent through the mediator the application's tournaments are
// stood up in, of the game the scenario names, in the competition it names, in the tournament it
// asks about, to the scores or the hoops and targets it typed, and to the players it names where it
// names any, less any part it said to leave out. A game is named by who won and who lost it, as it
// is kept. What is typed, the parts left out, the players a game is between, and the games the
// competition has, are adding a game's, in support/adding_games.rs; the competition a request asks
// about is found as correcting a competition finds it, in support/updating_competitions.rs; and
// what the competition recorded before is counted as competition_requests.rs counts it. Included
// by the steps of each feature that corrects a game.
use croquetscores_application::operations::competitions::add_game::GameRequest;
use croquetscores_application::operations::competitions::competition_operations::told_of;
use croquetscores_application::operations::competitions::correct_game::CorrectGame;
use croquetscores_domain::tournaments::competition::{Competition, GameId};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_games::{Side, Typing, leave_out, scores_typed};

// The game a scenario corrects: the one in which one player beat another, one the competition does
// not have, or one written as the scenario wrote it.
enum GameAsked<'a> {
    Of(&'a str, &'a str),
    NotHad,
    Written(String),
}

impl Accounts {
    // The game `asked` of the competition `competition`, as its id is written. Where the tournament
    // asked about is not kept, it is refused before the game is looked for, so any id will do.
    async fn game_written(&self, competition: &str, asked: GameAsked<'_>) -> String {
        match asked {
            GameAsked::Written(written) => written,
            GameAsked::Of(winner, loser) if self.tournament_is_kept().await => self
                .game_kept(competition, winner, loser)
                .await
                .id()
                .to_string(),
            GameAsked::Of(..) | GameAsked::NotHad => GameId::mint().to_string(),
        }
    }

    // Sent with what the scenario typed, and the players it named where it named any, less what
    // it said to leave out, which is then forgotten so that the next correcting says its own.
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
            scores: scores_typed(typing),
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
            Some(self.moment()),
        )
        .expect("a correcting");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    // That the competition `competition` has no game in which `winner` beat `loser` with the
    // scores `scores` as they are kept; both ways a scenario says a game's scores read alike.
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

// Done before ------------------------------------------------------------------------------------

// Built through the competition, as archiving a game would leave it, since archiving one is an
// operation of its own; by the account named, at the scenario's moment.
#[given(expr = "{string} has archived the game of {string} beating {string} in {string}")]
async fn has_archived(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let by = world.account_id_for(&address);
    let game = world.game_kept(&competition, &winner, &loser).await;
    let id = world
        .competition_called(&competition)
        .await
        .reference
        .id()
        .clone();
    let told = told_of(&world.the_tournament().await, &id).expect("the tournament's competition");
    let keeping = world.tournaments_keeping();
    let events = keeping.stream_events(id.value()).await;
    let mut kept = Competition::from_stream(id.clone(), &events).expect("a competition");
    kept.archive_game(game.id(), &told, &by, world.moment())
        .expect("archived");
    keeping
        .append(id.value(), events.len() as u64, &kept.hand_over())
        .await;
}

// Correcting -------------------------------------------------------------------------------------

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

#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
#[allow(clippy::too_many_arguments)]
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

#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to one won by the player written as "([^"]*)" (\S+) to (\S+)$"#
)]
#[allow(clippy::too_many_arguments)]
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

#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" corrects the Advantage game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) of (\S+) to (\S+) of (\S+)$"#
)]
#[allow(clippy::too_many_arguments)]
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
