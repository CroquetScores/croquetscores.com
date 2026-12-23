//! The steps of removing a tournament's national or international status, over the world of the
//! application's features about accounts and tournaments: removings sent through the mediator the
//! application's tournaments are stood up in, about the tournament the scenario looks at. What the
//! managers were emailed is read from what each email is filled with, in the steps every feature
//! about tournaments shares (`tournaments.rs`). Included by the steps of removing a tournament's
//! status.
use croquetscores_application::operations::tournaments::itself::remove_notable_status::RemoveNotableStatus;
use cucumber::when;

use crate::accounts::Accounts;

/// Removes the national or international status of the tournament the scenario looks at, as the
/// account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament, nothing keeps tournaments or reading its events fails, no part of the
/// application has been stood up, or sending the removal through the mediator panics, as
/// `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} removes the notable status of the tournament"
)]
async fn removes_the_status(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_about_the_tournament(account.value(), |account, tournament, at| {
            RemoveNotableStatus::new(account, tournament, at)
        })
        .await;
}
