//! The steps of moving a test's score up or down, over the world of the application's features
//! about accounts and tournaments: movings sent through the mediator the application's tournaments
//! are stood up in, of the game the scenario names, in the test it names, in the tournament it asks
//! about; and which game the test has first, and which second, read back as entering a player reads
//! the competition, in `support/entering_players.rs`. The way to move, where the scenario writes
//! it, is moving a team's step, in `support/moving_teams.rs`; the game a request names is
//! `game_requests.rs`'s, and the ids its players play it by are adding a game's, in
//! `support/adding_games.rs`; the tournament a request asks about is `team_requests.rs`'s; the
//! competition a request asks about is found as correcting a competition finds it, in
//! `support/updating_competitions.rs`; and what the competition recorded before is counted as
//! `competition_requests.rs` counts it. Included by the steps of each feature that moves a test's
//! game.
use croquetscores_application::operations::competitions::move_game::MoveGame;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::game_requests::GameAsked;

impl Accounts {
    /// Asks as `account` to move the game `asked` of the competition `competition` the way `way`,
    /// noting what the competition recorded before, and keeps what was answered or why it was
    /// refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, the tournament is kept and
    /// `competition` has no game named as it is asked, it wrote no competition's id and the
    /// tournament has no competition called `competition`, the application's tournaments are not
    /// stood up, reading the tournament's events fails or cannot be read, or the mediator panics on
    /// the request.
    async fn move_the_game(
        &mut self,
        account: &str,
        competition: &str,
        asked: GameAsked<'_>,
        way: &str,
    ) {
        let tournament = self.tournament_asked_about().await;
        let game = self.game_written(competition, asked).await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command = MoveGame::new(account, &tournament, &written, &game, way, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Moving -----------------------------------------------------------------------------------------

/// Moves the game of `winner` beating `loser` in `competition` the way `way`, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, `competition` has no
/// game of `winner` beating `loser`, or the scenario neither wrote a tournament nor looks at one,
/// the tournament is kept and `competition` has no game named as it is asked, it wrote no
/// competition's id and the tournament has no competition called `competition`, the application's
/// tournaments are not stood up, reading the tournament's events fails or cannot be read, or the
/// mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn moves(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            &way,
        )
        .await;
}

/// Moves the game of `winner` beating `loser` in `competition` the way `way`, as the account taken
/// hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, `competition` has no game of `winner` beating `loser`,
/// or the scenario neither wrote a tournament nor looks at one, the tournament is kept and
/// `competition` has no game named as it is asked, it wrote no competition's id and the tournament
/// has no competition called `competition`, the application's tournaments are not stood up, reading
/// the tournament's events fails or cannot be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to that account moves the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
    way: String,
) {
    let account = world.account_held();
    world
        .move_the_game(&account, &competition, GameAsked::Of(&winner, &loser), &way)
        .await;
}

/// Moves the game of `winner` beating `loser` in `competition` the way `way`, as the account
/// written as `written`.
///
/// # Panics
///
/// Where `competition` has no game of `winner` beating `loser`, or the scenario neither wrote a
/// tournament nor looks at one, the tournament is kept and `competition` has no game named as it is
/// asked, it wrote no competition's id and the tournament has no competition called `competition`,
/// the application's tournaments are not stood up, reading the tournament's events fails or cannot
/// be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" moves the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn written_account_moves(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    competition: String,
    way: String,
) {
    world
        .move_the_game(&written, &competition, GameAsked::Of(&winner, &loser), &way)
        .await;
}

/// Moves the game of `winner` beating `loser` in `competition` the way written, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has
/// written no way to move, `competition` has no game of `winner` beating `loser`, or the scenario
/// neither wrote a tournament nor looks at one, the tournament is kept and `competition` has no
/// game named as it is asked, it wrote no competition's id and the tournament has no competition
/// called `competition`, the application's tournaments are not stood up, reading the tournament's
/// events fails or cannot be read, or the mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the game of {string} beating {string} in {string} the way written"
)]
async fn moves_the_way_written(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world
        .move_the_game(
            account.value(),
            &competition,
            GameAsked::Of(&winner, &loser),
            &way,
        )
        .await;
}

/// Moves a game `competition` does not have the way `way`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, the tournament is kept and `competition` has no
/// game named as it is asked, it wrote no competition's id and the tournament has no competition
/// called `competition`, the application's tournaments are not stood up, reading the tournament's
/// events fails or cannot be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves a game "([^"]*)" does not have (up|down)$"#
)]
async fn moves_one_not_had(
    world: &mut Accounts,
    address: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_game(account.value(), &competition, GameAsked::NotHad, &way)
        .await;
}

/// Moves the game written as `written` in `competition` the way `way`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, the tournament is kept and `competition` has no
/// game named as it is asked, it wrote no competition's id and the tournament has no competition
/// called `competition`, the application's tournaments are not stood up, reading the tournament's
/// events fails or cannot be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the game written as "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn moves_written(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_game(
            account.value(),
            &competition,
            GameAsked::Written(written),
            &way,
        )
        .await;
}

// Then -------------------------------------------------------------------------------------------

/// Checks which game `competition` has in the place `place` names.
///
/// # Panics
///
/// Where it is another game, `competition` has no game there, `winner` or `loser` does not play it,
/// the scenario looks at no tournament, nothing is kept of it or of `competition`, or the
/// application's tournaments are not stood up or cannot be read.
#[then(regex = r#"^the (first|second) game of "([^"]*)" is of "([^"]*)" beating "([^"]*)"$"#)]
async fn game_in_place(
    world: &mut Accounts,
    place: String,
    competition: String,
    winner: String,
    loser: String,
) {
    let winner_id = world.game_player_called(&competition, &winner).await;
    let loser_id = world.game_player_called(&competition, &loser).await;
    let index = usize::from(place == "second");
    let competition_kept = world.competition_as_kept(&competition).await;
    let game = competition_kept
        .games()
        .get(index)
        .unwrap_or_else(|| panic!("{competition} has no {place} game."));
    assert_eq!(
        (game.winner(), game.loser()),
        (&winner_id, &loser_id),
        "The {place} game of {competition} is not of {winner} beating {loser}."
    );
}
