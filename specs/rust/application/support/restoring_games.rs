// The steps of restoring an archived game's score, over the world of the application's features
// about accounts and tournaments: restorings sent through the mediator the application's
// tournaments are stood up in, of the game the scenario names, in the competition it names, in the
// tournament it asks about. The game a request names is game_requests.rs's; whether the game is
// archived is archiving a game's, in support/archiving_games.rs; the competition a request asks
// about is found as correcting a competition finds it, in support/updating_competitions.rs; and
// what the competition recorded before is counted as competition_requests.rs counts it. Included
// by the steps of each feature that restores a game.
use croquetscores_application::operations::competitions::restore_game::RestoreGame;
use cucumber::{given, when};

use crate::accounts::Accounts;
use crate::game_requests::GameAsked;

impl Accounts {
    async fn restore_the_game(&mut self, account: &str, competition: &str, asked: GameAsked<'_>) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command = RestoreGame::new(account, &tournament, &written, &game, Some(self.moment()))
            .expect("a restoring");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
#[given(expr = "{string} has restored the game of {string} beating {string} in {string}")]
async fn has_restored(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .restore_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
    assert_eq!(world.failure, None, "Restoring the game was refused.");
}

// Restoring --------------------------------------------------------------------------------------

#[when(
    expr = "the reader signed in to the account for {string} restores the game of {string} beating {string} in {string}"
)]
async fn restores(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .restore_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
}

#[when(
    expr = "the reader signed in to that account restores the game of {string} beating {string} in {string}"
)]
async fn that_account_restores(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_held();
    world
        .restore_the_game(&account, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

#[when(
    expr = "the reader signed in to the account written as {string} restores the game of {string} beating {string} in {string}"
)]
async fn written_account_restores(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
) {
    world
        .restore_the_game(&written, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} restores a game {string} does not have"
)]
async fn restores_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .restore_the_game(account.value(), &competition, GameAsked::NotHad)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} restores the game written as {string} in {string}"
)]
async fn restores_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .restore_the_game(account.value(), &competition, GameAsked::Written(written))
        .await;
}
