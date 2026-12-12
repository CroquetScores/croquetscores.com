//! The steps of moving a player in a tournament's team up or down, over the world of the
//! application's features about accounts and tournaments: movings sent through the mediator the
//! application's tournaments are stood up in, of the player the scenario names, in the team it
//! looks at, and the team's players in their order, read back from where the tournament is kept.
//! The way to move, where the scenario writes it, is moving teams' step, in `moving_teams.rs`.
//! Included by the steps of moving a team's player.
use croquetscores_application::operations::tournaments::move_team_player::MoveTeamPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks as `account` to move the team's player `name` the way `way`, and keeps what was
    /// answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, it wrote no team and looks
    /// at none, it wrote no player and the team looked at has none called `name`, the application's
    /// tournaments are not stood up, reading the tournament's events fails or cannot be read, or
    /// the mediator panics on the request.
    async fn move_the_team_player(&mut self, account: &str, name: &str, way: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        let command = MoveTeamPlayer::new(account, &tournament, &team, &player, way, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// The name of the player in `place` among the team's, counted from 1 as a reader counts them.
    ///
    /// # Panics
    ///
    /// Where the team has no player in `place`, the scenario looks at no team, none of the
    /// tournaments it created has that team, the application's tournaments are not stood up or
    /// cannot be read, or what is kept of it is not a tournament.
    async fn team_player_in_place(&self, place: usize) -> String {
        self.the_team()
            .await
            .players()
            .get(place - 1)
            .map(|player| player.name().to_string())
            .unwrap_or_else(|| panic!("The team has no player in place {place}."))
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Moves the team's player `name` the way `way` as the account registered at `address`, and expects
/// it moved.
///
/// # Panics
///
/// Where moving the player is refused, `address` is not an email address or no account was
/// registered at it, or the scenario neither wrote a tournament nor looks at one, it wrote no team
/// and looks at none, it wrote no player and the team looked at has none called `name`, the
/// application's tournaments are not stood up, reading the tournament's events fails or cannot be
/// read, or the mediator panics on the request.
#[given(regex = r#"^"([^"]*)" has moved the team's player "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_team_player(account.value(), &name, &way)
        .await;
    assert_eq!(world.failure, None, "Moving the player was refused.");
}

/// Moves the team's player `name` the way `way` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no team and looks at none, it wrote no
/// player and the team looked at has none called `name`, the application's tournaments are not
/// stood up, reading the tournament's events fails or cannot be read, or the mediator panics on the
/// request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the team's player "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_team_player(account.value(), &name, &way)
        .await;
}

/// Moves the team's player `name` the way `way` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the scenario neither wrote a tournament nor looks at
/// one, it wrote no team and looks at none, it wrote no player and the team looked at has none
/// called `name`, the application's tournaments are not stood up, reading the tournament's events
/// fails, reading the tournament's events fails or cannot be read, or the mediator panics on the
/// request.
#[when(
    regex = r#"^the reader signed in to that account moves the team's player "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_team_player(&account, &name, &way).await;
}

/// Moves the team's player `name` the way written as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has
/// written no way to move, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// team and looks at none, it wrote no player and the team looked at has none called `name`, the
/// application's tournaments are not stood up, reading the tournament's events fails or cannot be
/// read, or the mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the team's player {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world
        .move_the_team_player(account.value(), &name, &way)
        .await;
}

/// Checks the team's first player.
///
/// # Panics
///
/// Where it is another player, the team has none, the scenario looks at no team, none of the
/// tournaments it created has that team, the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the team's first player is {string}")]
async fn first_player(world: &mut Accounts, name: String) {
    assert_eq!(world.team_player_in_place(1).await, name);
}

/// Checks the team's second player.
///
/// # Panics
///
/// Where it is another player, the team has fewer than two, the scenario looks at no team, none of
/// the tournaments it created has that team, the application's tournaments are not stood up or
/// cannot be read.
#[then(expr = "the team's second player is {string}")]
async fn second_player(world: &mut Accounts, name: String) {
    assert_eq!(world.team_player_in_place(2).await, name);
}
