// The steps of taking somebody off a tournament's scorers, over the world of the application's
// features about accounts and tournaments: takings off sent through the mediator the application's
// tournaments are stood up in, of the account named, about the tournament the scenario looks at.
// Included by the steps of taking a scorer off.
use croquetscores_application::operations::tournaments::remove_scorer::RemoveScorer;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    async fn take_a_scorer_off(&mut self, account: &str) {
        let scorer = self.account_named();
        self.ask_about_the_tournament(account, |account, tournament, at| {
            RemoveScorer::new(account, tournament, &scorer, at)
        })
        .await;
    }
}

#[when(
    expr = "the reader signed in to the account for {string} takes the account named off the scorers of the tournament"
)]
async fn takes_off(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.take_a_scorer_off(account.value()).await;
}

#[when(
    expr = "the reader signed in to that account takes the account named off the scorers of the tournament"
)]
async fn that_account_takes_off(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.take_a_scorer_off(&account).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} takes the account named off the scorers of the tournament"
)]
async fn the_account_written_as_takes_off(world: &mut Accounts, written: String) {
    world.take_a_scorer_off(&written).await;
}
