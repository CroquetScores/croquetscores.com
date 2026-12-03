// The steps of archiving a tournament, over the world of the application's features about accounts
// and tournaments: archivings sent through the mediator the application's tournaments are stood up
// in, about the tournament the scenario looks at. Included by the steps of archiving a tournament.
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournament;
use cucumber::when;

use crate::accounts::Accounts;

#[when(expr = "the reader signed in to the account for {string} archives the tournament")]
async fn archives(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_about_the_tournament(account.value(), ArchiveTournament::new)
        .await;
}

#[when(expr = "the reader signed in to that account archives the tournament")]
async fn that_account_archives(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world
        .ask_about_the_tournament(&account, ArchiveTournament::new)
        .await;
}

#[when(expr = "the reader signed in to the account written as {string} archives the tournament")]
async fn the_account_written_as_archives(world: &mut Accounts, written: String) {
    world
        .ask_about_the_tournament(&written, ArchiveTournament::new)
        .await;
}
