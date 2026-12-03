// The steps of restoring a tournament, over the world of the application's features about accounts
// and tournaments: restorings sent through the mediator the application's tournaments are stood up
// in, about the tournament the scenario looks at. Included by the steps of restoring a tournament.
use croquetscores_application::operations::tournaments::restore_tournament::RestoreTournament;
use cucumber::when;

use crate::accounts::Accounts;

#[when(expr = "the reader signed in to the account for {string} restores the tournament")]
async fn restores(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_about_the_tournament(account.value(), RestoreTournament::new)
        .await;
}

#[when(expr = "the reader signed in to that account restores the tournament")]
async fn that_account_restores(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world
        .ask_about_the_tournament(&account, RestoreTournament::new)
        .await;
}

#[when(expr = "the reader signed in to the account written as {string} restores the tournament")]
async fn the_account_written_as_restores(world: &mut Accounts, written: String) {
    world
        .ask_about_the_tournament(&written, RestoreTournament::new)
        .await;
}
