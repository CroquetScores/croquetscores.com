//! The steps of moving a tournament's player up or down, over the world of the application's
//! features about accounts and tournaments: movings sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario names, in the tournament it asks about,
//! and the tournament's players in their order, read back from where the tournament is kept. The
//! way to move, where the scenario writes it, is moving a team's step, in
//! `support/tournaments/its_teams/moving_teams.rs`, and the player a request asks about is found as
//! entering one finds them, in `support/competitions/entering_players.rs`. Included by the steps of
//! moving a tournament's player.
use croquetscores_application::operations::tournaments::its_players::move_player::MovePlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::entering_players::place_counted;

impl Accounts {
    /// Asks as `account` to move the player `name` the way `way`, and keeps what was answered or
    /// why it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, it wrote no player and the
    /// tournament it looks at has no player called `name`, the application's tournaments are not
    /// stood up or cannot be read, or the mediator panics on the request. Where
    /// `player_asked_about` does, as it says.
    async fn move_the_player(&mut self, account: &str, name: &str, way: &str) {
        self.move_the_player_to(account, name, way, None).await;
    }

    /// Asks as `account` to move the player `name` the way `way`, to the place `place` where it
    /// says one, and keeps what was answered or why it was refused.
    ///
    /// # Panics
    ///
    /// As `move_the_player` does.
    async fn move_the_player_to(
        &mut self,
        account: &str,
        name: &str,
        way: &str,
        place: Option<i64>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let player = self.player_asked_about(Some(name)).await;
        let command =
            MovePlayer::new(account, &tournament, &player, way, self.moment()).to_place(place);
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// The name of the player in `place` among the tournament's, in the order the tournament puts
    /// them, counted from 1 as a reader counts them.
    ///
    /// # Panics
    ///
    /// Where the tournament has no player in `place`, the scenario looks at no tournament, nothing
    /// is kept of it, or the application's tournaments are not stood up or cannot be read.
    async fn tournament_player_in_place(&self, place: usize) -> String {
        self.the_tournament()
            .await
            .players()
            .get(place - 1)
            .unwrap_or_else(|| panic!("The tournament has no player in place {place}."))
            .name()
            .to_string()
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Moves the player `name` the way `way` as the account registered at `address`, and expects it
/// moved.
///
/// # Panics
///
/// Where moving the player is refused, `address` is not an email address or no account was
/// registered at it, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// player and the tournament it looks at has no player called `name`, the application's tournaments
/// are not stood up or cannot be read, or the mediator
/// panics on the request.
#[given(regex = r#"^"([^"]*)" has moved the player "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_player(account.value(), &name, &way).await;
    assert_eq!(world.failure, None, "Moving the player was refused.");
}

/// Moves the player `name` the way `way` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no player and the tournament it looks at
/// has no player called `name`, the application's tournaments are not stood up or cannot be read,
/// or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_player(account.value(), &name, &way).await;
}

/// Moves the player `name` the way `way` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the scenario neither wrote a tournament nor looks at
/// one, it wrote no player and the tournament it looks at has no player called `name`, the
/// application's tournaments are not stood up or cannot be read, or the mediator panics on the
/// request.
#[when(regex = r#"^the reader signed in to that account moves the player "([^"]*)" (up|down)$"#)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_player(&account, &name, &way).await;
}

/// Moves the player `name` the way `way` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario neither wrote a tournament nor looks at one, it wrote no player and the
/// tournament it looks at has no player called `name`, the application's tournaments are not stood
/// up or cannot be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" moves the player "([^"]*)" (up|down)$"#
)]
async fn the_account_written_as_moves(
    world: &mut Accounts,
    written: String,
    name: String,
    way: String,
) {
    world.move_the_player(&written, &name, &way).await;
}

/// Moves the player `name` the way written as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has
/// written no way to move, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// player and the tournament it looks at has no player called `name`, the application's tournaments
/// are not stood up or cannot be read, or the mediator
/// panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the player {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world.move_the_player(account.value(), &name, &way).await;
}

/// Checks the tournament's first player.
///
/// # Panics
///
/// Where it is another player, the tournament has none, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's first player is {string}")]
async fn first_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(1).await, name);
}

/// Checks the tournament's second player.
///
/// # Panics
///
/// Where it is another player, the tournament has fewer than two, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the tournament's second player is {string}")]
async fn second_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(2).await, name);
}

/// Checks the tournament's third player.
///
/// # Panics
///
/// Where it is another player, the tournament has fewer than three, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the tournament's third player is {string}")]
async fn third_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(3).await, name);
}

/// Moves the player `name` to the place `place`, as the account registered at `address`.
///
/// # Panics
///
/// Where `place` is not first to fifth, and as moving the player up or down does.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" to the (first|second|third|fourth|fifth) place$"#
)]
async fn moves_to_the_place(world: &mut Accounts, address: String, name: String, place: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_player_to(account.value(), &name, "to", Some(place_counted(&place)))
        .await;
}

/// Moves the player `name` to a place without saying which, as the account registered at
/// `address`.
///
/// # Panics
///
/// As moving the player up or down does.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" to no place$"#
)]
async fn moves_to_no_place(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_player_to(account.value(), &name, "to", None)
        .await;
}
