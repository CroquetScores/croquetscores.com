//! The steps of restoring an archived player in a tournament's team, over the world of the
//! application's features about accounts and tournaments: restorings sent through the mediator the
//! application's tournaments are stood up in, of the player the scenario names, in the team it
//! looks at. Whether a player is archived is archiving's step, in `archiving_team_players.rs`.
//! Included by the steps of each feature that restores a team's player.
use croquetscores_application::operations::tournaments::its_teams::restore_team_player::RestoreTeamPlayer;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the restoring of the team's player `name`, as the account written as `account` asks,
    /// and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one; where it wrote no team and
    /// looks at none; where it wrote no player and the team looked at has none called `name`, or
    /// cannot be found; or where no part of the application has been stood up, or a behaviour or
    /// the handler panics on the request, as `Mediator::send` says.
    async fn restore_the_team_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        let command = RestoreTeamPlayer::new(account, &tournament, &team, &player, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Restores the team's player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where restoring the player is refused, or `address` is not an email address or no account was
/// registered at it; or where the restoring cannot be sent, as `restore_the_team_player` says.
#[given(expr = "{string} has restored the team's player {string}")]
async fn has_restored(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team_player(account.value(), &name).await;
    assert_eq!(world.failure, None, "Restoring the player was refused.");
}

/// Restores the team's player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the restoring
/// cannot be sent, as `restore_the_team_player` says.
#[when(
    expr = "the reader signed in to the account for {string} restores the team's player {string}"
)]
async fn restores(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team_player(account.value(), &name).await;
}

/// Restores the team's player `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the restoring cannot be sent, as
/// `restore_the_team_player` says.
#[when(expr = "the reader signed in to that account restores the team's player {string}")]
async fn that_account_restores(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.restore_the_team_player(&account, &name).await;
}
