// The steps of archiving a game's score, over the world of the application's features about
// accounts and tournaments: archivings sent through the mediator the application's tournaments are
// stood up in, of the game the scenario names, in the competition it names, in the tournament it
// asks about; and whether the game is archived, read back from where the competition is kept. The
// game a request names is game_requests.rs's, and the games the competition has adding a game's, in
// support/adding_games.rs; the competition a request asks about is found as correcting a
// competition finds it, in support/updating_competitions.rs; and what the competition recorded
// before is counted as competition_requests.rs counts it. Included by the steps of each feature
// that archives a game, or that needs one archived.
use croquetscores_application::operations::competitions::archive_game::ArchiveGame;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::game_requests::GameAsked;

impl Accounts {
    async fn archive_the_game(&mut self, account: &str, competition: &str, asked: GameAsked<'_>) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command = ArchiveGame::new(account, &tournament, &written, &game, Some(self.moment()))
            .expect("an archiving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    // Whether the game in which `winner` beat `loser` in the competition `competition` is
    // archived, as it is kept.
    async fn game_archived(&self, competition: &str, winner: &str, loser: &str) -> bool {
        self.game_kept(competition, winner, loser).await.archived()
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
#[given(expr = "{string} has archived the game of {string} beating {string} in {string}")]
async fn has_archived(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .archive_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
    assert_eq!(world.failure, None, "Archiving the game was refused.");
}

// Archiving --------------------------------------------------------------------------------------

#[when(
    expr = "the reader signed in to the account for {string} archives the game of {string} beating {string} in {string}"
)]
async fn archives(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .archive_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
}

#[when(
    expr = "the reader signed in to that account archives the game of {string} beating {string} in {string}"
)]
async fn that_account_archives(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_held();
    world
        .archive_the_game(&account, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

#[when(
    expr = "the reader signed in to the account written as {string} archives the game of {string} beating {string} in {string}"
)]
async fn written_account_archives(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
) {
    world
        .archive_the_game(&written, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} archives a game {string} does not have"
)]
async fn archives_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .archive_the_game(account.value(), &competition, GameAsked::NotHad)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} archives the game written as {string} in {string}"
)]
async fn archives_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .archive_the_game(account.value(), &competition, GameAsked::Written(written))
        .await;
}

// Then -------------------------------------------------------------------------------------------

#[then(expr = "the game of {string} beating {string} in {string} is archived")]
async fn is_archived(world: &mut Accounts, winner: String, loser: String, competition: String) {
    assert!(world.game_archived(&competition, &winner, &loser).await);
}

#[then(expr = "the game of {string} beating {string} in {string} is not archived")]
async fn is_not_archived(world: &mut Accounts, winner: String, loser: String, competition: String) {
    assert!(!world.game_archived(&competition, &winner, &loser).await);
}
