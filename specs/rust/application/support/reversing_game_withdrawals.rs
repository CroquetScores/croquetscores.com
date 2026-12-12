//! The steps of reversing the withdrawal of a game's score, over the world of the application's
//! features about accounts and tournaments: reversings sent through the mediator the application's
//! tournaments are stood up in, of the game the scenario names, in the competition it names, in the
//! tournament it asks about. Whether the game is withdrawn is `withdrawing_games.rs`'s to read
//! back; the game a request names is `game_requests.rs`'s; the competition a request asks about is
//! found as correcting a competition finds it, in `support/updating_competitions.rs`; and what the
//! competition recorded before is counted as `competition_requests.rs` counts it. Included by the
//! steps of each feature that reverses the withdrawal of a game, or that needs one reversed.
use croquetscores_application::operations::competitions::reverse_game_withdrawal::ReverseGameWithdrawal;
use cucumber::{given, when};

use crate::accounts::Accounts;
use crate::game_requests::GameAsked;

impl Accounts {
    /// Sends the reversing of the withdrawal of the game `asked` in the competition `competition`,
    /// as the account written as `account` asks, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one; where the tournament is kept
    /// and has no competition called `competition`, or the competition has no game of the players
    /// named; where the application's tournaments are not stood up, reading the tournament's events
    /// fails, reading the tournament's events fails or cannot be read; or where a behaviour or the
    /// handler panics on the request, as `Mediator::send` says.
    async fn reverse_the_game_withdrawal(
        &mut self,
        account: &str,
        competition: &str,
        asked: GameAsked<'_>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command =
            ReverseGameWithdrawal::new(account, &tournament, &written, &game, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Reverses the withdrawal of the game of `winner` beating `loser`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where reversing it is refused, or `address` is not an email address or no account was registered
/// at it; or where the reversing cannot be sent, as `reverse_the_game_withdrawal` says.
#[given(
    expr = "{string} has reversed the withdrawal of the game of {string} beating {string} in {string}"
)]
async fn has_reversed(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .reverse_the_game_withdrawal(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
    assert_eq!(
        world.failure, None,
        "Reversing the game's withdrawal was refused."
    );
}

// Reversing --------------------------------------------------------------------------------------

/// Reverses the withdrawal of the game of `winner` beating `loser`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the reversing
/// cannot be sent, as `reverse_the_game_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of the game of {string} beating {string} in {string}"
)]
async fn reverses(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .reverse_the_game_withdrawal(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
        )
        .await;
}

/// Reverses the withdrawal of the game of `winner` beating `loser`, as the account the scenario
/// took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the reversing cannot be sent, as
/// `reverse_the_game_withdrawal` says.
#[when(
    expr = "the reader signed in to that account reverses the withdrawal of the game of {string} beating {string} in {string}"
)]
async fn that_account_reverses(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_held();
    world
        .reverse_the_game_withdrawal(&account, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

/// Reverses the withdrawal of the game of `winner` beating `loser`, as the account written as
/// `written`.
///
/// # Panics
///
/// Where the reversing cannot be sent, as `reverse_the_game_withdrawal` says.
#[when(
    expr = "the reader signed in to the account written as {string} reverses the withdrawal of the game of {string} beating {string} in {string}"
)]
async fn written_account_reverses(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
) {
    world
        .reverse_the_game_withdrawal(&written, &competition, GameAsked::Of(&winner, &loser))
        .await;
}

/// Reverses the withdrawal of a game the competition does not have, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the reversing
/// cannot be sent, as `reverse_the_game_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of a game {string} does not have"
)]
async fn reverses_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .reverse_the_game_withdrawal(account.value(), &competition, GameAsked::NotHad)
        .await;
}

/// Reverses the withdrawal of the game written as `written`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the reversing
/// cannot be sent, as `reverse_the_game_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of the game written as {string} in {string}"
)]
async fn reverses_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .reverse_the_game_withdrawal(account.value(), &competition, GameAsked::Written(written))
        .await;
}
