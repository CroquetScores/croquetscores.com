//! The steps of restoring a tournament's archived player, over the world of the application's
//! features about accounts and tournaments: restorings sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario names in the tournament it looks at.
//! Whether the player is archived is said in
//! `support/tournaments/its_players/archiving_players.rs`. Included by the steps of each feature
//! that restores a tournament's player.
use croquetscores_application::operations::tournaments::its_players::restore_player::RestorePlayer;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the restoring of the player `name`, or of the one the scenario said is asked about
    /// where `name` is nothing, as the account written as `account` asks, and keeps what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one; where the tournament looked
    /// at has no player called `name`; or where no part of the application has been stood up, or a
    /// behaviour or the handler panics on the request, as `Mediator::send` says. Where
    /// `player_asked_about` does, as it says.
    async fn restore_the_player(&mut self, account: &str, name: Option<&str>) {
        let tournament = self.tournament_asked_about().await;
        let player = self.player_asked_about(name).await;
        let command = RestorePlayer::new(account, &tournament, &player, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Restores the player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where restoring the player is refused, or `address` is not an email address or no account was
/// registered at it; or where the restoring cannot be sent, as `restore_the_player` says.
#[given(expr = "{string} has restored the player {string}")]
async fn has_restored(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_player(account.value(), Some(&name)).await;
    assert_eq!(world.failure, None, "Restoring the player was refused.");
}

/// Restores the player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the restoring
/// cannot be sent, as `restore_the_player` says.
#[when(expr = "the reader signed in to the account for {string} restores the player {string}")]
async fn restores(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_player(account.value(), Some(&name)).await;
}

/// The player the scenario said is asked about, written as it said.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the restoring
/// cannot be sent, as `restore_the_player` says.
#[when(expr = "the reader signed in to the account for {string} restores the player asked about")]
async fn restores_the_one_asked_about(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.restore_the_player(account.value(), None).await;
}

/// Restores the player `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the restoring cannot be sent, as
/// `restore_the_player` says.
#[when(expr = "the reader signed in to that account restores the player {string}")]
async fn that_account_restores(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.restore_the_player(&account, Some(&name)).await;
}
