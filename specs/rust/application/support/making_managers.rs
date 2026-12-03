// The steps of making somebody a manager of a tournament, over the world of the application's
// features about accounts and tournaments: makings sent through the mediator the application's
// tournaments are stood up in, of the address typed, about the tournament the scenario looks at.
// Included by the steps of making a manager.
use croquetscores_application::operations::tournaments::add_manager::AddManager;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    async fn make_a_manager(&mut self, account: &str) {
        let address = self.address_typed();
        self.ask_about_the_tournament(account, |account, tournament, at| {
            AddManager::new(account, tournament, &address, at)
        })
        .await;
    }
}

#[when(
    expr = "the reader signed in to the account for {string} makes the address typed a manager of the tournament"
)]
async fn makes(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.make_a_manager(account.value()).await;
}

#[when(
    expr = "the reader signed in to that account makes the address typed a manager of the tournament"
)]
async fn that_account_makes(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.make_a_manager(&account).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} makes the address typed a manager of the tournament"
)]
async fn the_account_written_as_makes(world: &mut Accounts, written: String) {
    world.make_a_manager(&written).await;
}
