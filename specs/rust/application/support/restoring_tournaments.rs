//! The steps of restoring a tournament, over the world of the application's features about accounts
//! and tournaments: restorings sent through the mediator the application's tournaments are stood up
//! in, about the tournament the scenario looks at, and a tournament restored before the request a
//! scenario is about. Included by the steps of restoring a tournament, and of the lists a restored
//! tournament comes back to.
use croquetscores_application::operations::tournaments::restore_tournament::RestoreTournament;
use cucumber::{given, when};

use crate::accounts::Accounts;

/// Restores the tournament looked at as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the restoring
/// cannot be sent, as `ask_about_the_tournament` says.
#[when(expr = "the reader signed in to the account for {string} restores the tournament")]
async fn restores(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_about_the_tournament(account.value(), |account, tournament, at| {
            RestoreTournament::new(account, tournament, at)
        })
        .await;
}

/// Restores the tournament looked at as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the restoring cannot be sent, as
/// `ask_about_the_tournament` says.
#[when(expr = "the reader signed in to that account restores the tournament")]
async fn that_account_restores(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world
        .ask_about_the_tournament(&account, |account, tournament, at| {
            RestoreTournament::new(account, tournament, at)
        })
        .await;
}

/// Restores the tournament looked at as the account written as `written`.
///
/// # Panics
///
/// Where the restoring cannot be sent, as `ask_about_the_tournament` says.
#[when(expr = "the reader signed in to the account written as {string} restores the tournament")]
async fn the_account_written_as_restores(world: &mut Accounts, written: String) {
    world
        .ask_about_the_tournament(&written, |account, tournament, at| {
            RestoreTournament::new(account, tournament, at)
        })
        .await;
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. The tournament is then the one the scenario looks at.
/// Restores the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where restoring is refused, `address` is not an email address or no account was registered at
/// it, or no tournament called `name` was created; or where the restoring cannot be sent, as
/// `ask_about_the_tournament` says.
#[given(expr = "{string} has restored the tournament {string}")]
async fn has_restored_the_named_tournament(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.tournaments.looking = Some(world.tournament_named(&name));
    world
        .ask_about_the_tournament(account.value(), |account, tournament, at| {
            RestoreTournament::new(account, tournament, at)
        })
        .await;
    assert_eq!(world.failure, None, "Restoring was refused.");
}
