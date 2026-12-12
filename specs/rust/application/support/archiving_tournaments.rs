//! The steps of archiving a tournament, over the world of the application's features about accounts
//! and tournaments: archivings sent through the mediator the application's tournaments are stood up
//! in, about the tournament the scenario looks at. Included by the steps of archiving a tournament.
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournament;
use cucumber::{given, when};

use crate::accounts::Accounts;

/// Archives the tournament looked at as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament, the application's tournaments are not stood up or cannot be read, or no part
/// of the application has been stood up or the archiving panics in the mediator, as
/// `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} archives the tournament")]
async fn archives(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_about_the_tournament(account.value(), |account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
}

/// Archives the tournament looked at as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament, the application's
/// tournaments are not stood up or cannot be read, or no part of the application has been stood up
/// or the archiving panics in the mediator, as `Mediator::send` says.
#[when(expr = "the reader signed in to that account archives the tournament")]
async fn that_account_archives(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world
        .ask_about_the_tournament(&account, |account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
}

/// Archives the tournament looked at as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, the application's tournaments are not stood up or
/// cannot be read, or no part of the application has been stood up or the archiving panics in the
/// mediator, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account written as {string} archives the tournament")]
async fn the_account_written_as_archives(world: &mut Accounts, written: String) {
    world
        .ask_about_the_tournament(&written, |account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. The tournament is then the one the scenario looks at.
/// Archives the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, the application's tournaments are not stood up or cannot be read, no part of
/// the application has been stood up or the archiving panics in the mediator, as `Mediator::send`
/// says, or it was refused.
#[given(expr = "{string} has archived the tournament {string}")]
async fn has_archived_the_named_tournament(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.tournaments.looking = Some(world.tournament_named(&name));
    world
        .ask_about_the_tournament(account.value(), |account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
    assert_eq!(world.failure, None, "Archiving was refused.");
}
