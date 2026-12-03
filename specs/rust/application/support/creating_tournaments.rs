// The steps of creating a tournament, over the world of the application's features about accounts
// and tournaments: creations sent through the mediator the application's tournaments are stood up
// in, and what they were answered with and what they kept read back. Included by the steps of
// creating a tournament.
use croquetscores_application::operations::tournaments::create_tournament::{
    CreateTournament, CreatedTournament,
};
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    // Sends the tournament the scenario describes to be created, as the reader signed in to the
    // account written as `account`, and looks at it where it was.
    async fn create_the_tournament(&mut self, account: &str) {
        let command = CreateTournament::new(
            account,
            &self.website_asked_from(),
            self.tournament_to_create(true),
            Some(self.moment()),
        )
        .expect("a creating");
        let outcome = self.mediator().send(command).await;
        let answer = self.answered_or_refused(outcome);
        if let Some(created) = &answer {
            let name = self.tournament_to_create(true).name;
            self.created_tournament(created.id.clone(), &name);
        }
        self.tournaments.answer = answer;
    }

    fn the_answer(&self) -> &CreatedTournament {
        self.tournaments
            .answer
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }

    // The first event of the tournament the request created, as it was kept.
    async fn the_creation(&self) -> serde_json::Value {
        let id = self.the_answer().id.clone();
        self.tournaments_keeping()
            .tournament_events(&id)
            .await
            .first()
            .expect("The tournament recorded nothing.")
            .data()
    }
}

#[when(expr = "the reader signed in to the account for {string} creates the tournament")]
async fn creates(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.create_the_tournament(account.value()).await;
}

#[when(expr = "the reader signed in to that account creates the tournament")]
async fn that_account_creates(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.create_the_tournament(&account).await;
}

#[when(expr = "the reader signed in to the account written as {string} creates the tournament")]
async fn the_account_written_as_creates(world: &mut Accounts, written: String) {
    world.create_the_tournament(&written).await;
}

#[then(expr = "it is answered with the address {string}")]
fn answered_with_the_address(world: &mut Accounts, address: String) {
    assert_eq!(world.the_answer().address.to_string(), address);
}

#[then(expr = "the tournament it answered with is kept")]
async fn answered_with_is_kept(world: &mut Accounts) {
    let id = world.the_answer().id.clone();
    assert!(world.tournaments_keeping().tournament(&id).await.is_some());
}

#[then(expr = "the tournament's creation was caused by the account for {string}")]
async fn creation_caused_by(world: &mut Accounts, address: String) {
    let account: AccountId = world.account_id_for(&address);
    assert_eq!(
        world.the_creation().await["createdBy"].as_str(),
        Some(account.value())
    );
}

#[then(expr = "the tournament's creation happened at {string}")]
async fn creation_happened_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_creation().await["occurredAt"].as_str(),
        Some(moment.as_str())
    );
}

#[then(expr = "the two tournaments have different ids")]
fn different_ids(world: &mut Accounts) {
    let [first, second] = world.tournaments.created.as_slice() else {
        panic!("Two were not created: {:?}", world.tournaments.created);
    };
    assert_ne!(first, second);
}
