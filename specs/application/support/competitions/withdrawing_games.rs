//! The steps of withdrawing a game's score, over the world of the application's features about
//! accounts and tournaments: withdrawings sent through the mediator the application's tournaments
//! are stood up in, of the game the scenario names, in the competition it names, in the tournament
//! it asks about; and whether the game is withdrawn, read back from where the competition is kept.
//! The game a request names is `game_requests.rs`'s, and the games the competition has adding a
//! game's, in `support/competitions/adding_games.rs`; the competition a request asks about is found
//! as correcting a competition finds it, in `support/competitions/updating_competitions.rs`; and
//! what the competition recorded before is counted as `competition_requests.rs` counts it. Included
//! by the steps of each feature that withdraws a game, or that needs one withdrawn.
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGame;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::game_requests::GameAsked;

impl Accounts {
    /// Sends the withdrawal of the game `asked` of the competition `competition` from the account
    /// written as `account`, noting what the competition recorded before and what it was answered
    /// with.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament is kept but has no
    /// competition called `competition`, or no game `asked` where it names the players, or the
    /// mediator panics on the request.
    async fn withdraw_the_game(&mut self, account: &str, competition: &str, asked: GameAsked<'_>) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command = WithdrawGame::new(account, &tournament, &written, &game, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// Whether the game in which `winner` beat `loser` in the competition `competition` is
    /// withdrawn, as it is kept.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament or nothing is kept of it, or it has no game of
    /// `winner` beating `loser` in a competition called `competition` whose events can be read
    /// back.
    async fn game_withdrawn(&self, competition: &str, winner: &str, loser: &str) -> bool {
        self.game_kept(competition, winner, loser).await.withdrawn()
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Withdraws the game of `winner` beating `loser` in the competition `competition` from the account
/// registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament is
/// kept and has no game of `winner` beating `loser` in the competition `competition`, or the
/// withdrawal was refused or cannot be sent, as `withdraw_the_game` says.
#[given(expr = "{string} has withdrawn the game of {string} beating {string} in {string}")]
async fn has_withdrawn(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .withdraw_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
    assert_eq!(world.failure, None, "Withdrawing the game was refused.");
}

// Withdrawing ------------------------------------------------------------------------------------

/// Withdraws the game of `winner` beating `loser` in the competition `competition` from the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament is
/// kept and has no game of `winner` beating `loser` in the competition `competition`, or the
/// request cannot be sent, as `withdraw_the_game` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws the game of {string} beating {string} in {string}"
)]
async fn withdraws(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .withdraw_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
}

/// Withdraws the game of `winner` beating `loser` in the competition `competition` from the account
/// the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the tournament is kept and has no game of `winner`
/// beating `loser` in the competition `competition`, or the request cannot be sent, as
/// `withdraw_the_game` says.
#[when(
    expr = "the reader signed in to that account withdraws the game of {string} beating {string} in {string}"
)]
async fn that_account_withdraws(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_held();
    world
        .withdraw_the_game(&account, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

/// Withdraws the game of `winner` beating `loser` in the competition `competition` from the account
/// written as `written`.
///
/// # Panics
///
/// Where the tournament is kept and has no game of `winner` beating `loser` in the competition
/// `competition`, or the request cannot be sent, as `withdraw_the_game` says.
#[when(
    expr = "the reader signed in to the account written as {string} withdraws the game of {string} beating {string} in {string}"
)]
async fn written_account_withdraws(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
) {
    world
        .withdraw_the_game(&written, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

/// Withdraws a game the competition `competition` has never had, from the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `withdraw_the_game` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws a game {string} does not have"
)]
async fn withdraws_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .withdraw_the_game(account.value(), &competition, GameAsked::NotHad)
        .await;
}

/// Withdraws the game written as `written` in the competition `competition` from the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `withdraw_the_game` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws the game written as {string} in {string}"
)]
async fn withdraws_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .withdraw_the_game(account.value(), &competition, GameAsked::Written(written))
        .await;
}

// Then -------------------------------------------------------------------------------------------

/// Checks the game of `winner` beating `loser` in the competition `competition` is withdrawn.
///
/// # Panics
///
/// Where it is not, or the game cannot be found, as `game_withdrawn` says.
#[then(expr = "the game of {string} beating {string} in {string} is withdrawn")]
async fn is_withdrawn(world: &mut Accounts, winner: String, loser: String, competition: String) {
    assert!(world.game_withdrawn(&competition, &winner, &loser).await);
}

/// Checks the game of `winner` beating `loser` in the competition `competition` is not withdrawn.
///
/// # Panics
///
/// Where it is, or the game cannot be found, as `game_withdrawn` says.
#[then(expr = "the game of {string} beating {string} in {string} is not withdrawn")]
async fn is_not_withdrawn(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    assert!(!world.game_withdrawn(&competition, &winner, &loser).await);
}
