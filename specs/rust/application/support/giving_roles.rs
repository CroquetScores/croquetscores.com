// The steps of giving roles, over the world of the application's features about accounts:
// requests sent through the mediator the application's accounts are stood up in, as an
// administrator sends them from the accounts page. Included by the steps of giving a role.
use croquetscores_application::operations::accounts::add_role::AddRole;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, role_called, role_written};

impl Accounts {
    async fn give_the_role(&mut self, asking: &str) {
        let command = AddRole::new(
            asking,
            &role_written(self.role.as_deref().expect("No role has been given.")),
            self.role_to.as_deref().expect("No address has been given."),
            Some(self.moment()),
        )
        .expect("a giving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    // Who caused the last thing the account at `address` recorded, as its event was kept.
    async fn last_caused_by(&self, address: &str) -> String {
        let id = self.the_account_at(address).await.id().clone();
        let events = self.events_of(&id).await;
        let (_, data) = events.last().expect("The account has recorded nothing.");
        data.get("createdBy")
            .and_then(serde_json::Value::as_str)
            .expect("The event says who caused it.")
            .to_owned()
    }
}

#[given(expr = "the address to give the role to is given as {string}")]
fn the_address_to_give_it_to(world: &mut Accounts, address: String) {
    world.role_to = Some(address);
}

#[given(expr = "the role to give is given as {string}")]
fn the_role_to_give(world: &mut Accounts, role: String) {
    world.role = Some(role);
}

#[when(expr = "the reader signed in to the account for {string} gives the role")]
async fn gives_the_role(world: &mut Accounts, address: String) {
    let asking = world.the_account_at(&address).await.id().value().to_owned();
    world.give_the_role(&asking).await;
}

#[when(expr = "the reader signed in to an account nobody has gives the role")]
async fn nobody_gives_the_role(world: &mut Accounts) {
    world.give_the_role(AccountId::mint().value()).await;
}

#[when(expr = "the reader signed in to the account written as {string} gives the role")]
async fn written_as_gives_the_role(world: &mut Accounts, asking: String) {
    world.give_the_role(&asking).await;
}

// Whether `account` holds `role`, as the account says: the Administrator role by being one, and a
// world ranking officer's by looking after its sport's rankings.
pub fn holds(account: &Account, role: Role) -> bool {
    role.sport_of_world_ranking_officer().map_or_else(
        || account.is_administrator(),
        |sport| account.world_ranking_sports().contains(&sport),
    )
}

#[then(expr = "the account for {string} holds the role {string}")]
async fn holds_the_role(world: &mut Accounts, address: String, role: String) {
    let account = world.the_account_at(&address).await;
    assert!(
        holds(&account, role_called(&role)),
        "It does not hold {role}."
    );
}

#[then(
    expr = "the last thing the account for {string} recorded was caused by the account for {string}"
)]
async fn caused_by(world: &mut Accounts, address: String, by: String) {
    let by = world.the_account_at(&by).await.id().to_string();
    assert_eq!(world.last_caused_by(&address).await, by);
}

#[then(
    expr = "the last thing the account for {string} recorded was not caused by the account for {string}"
)]
async fn not_caused_by(world: &mut Accounts, address: String, by: String) {
    let by = world.the_account_at(&by).await.id().to_string();
    assert_ne!(world.last_caused_by(&address).await, by);
}
