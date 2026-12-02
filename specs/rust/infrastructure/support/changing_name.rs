// The steps of changing what an account is called, over the world of what keeps accounts: the
// application's mediator, validating each change and running it in a transaction, with its handler
// over the accounts. Included by the steps of changing a name.
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::change_name::{
    ChangeName, ChangeNameHandler, ChangeNameValidator,
};
use croquetscores_application::validation_behaviour::{ValidationBehaviour, broken_by};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    async fn change_name(&mut self, account: String) {
        let name = self.new_name.clone().expect("No new name has been given.");
        let command = ChangeName::new(&account, &name, Some(self.moment())).expect("a change");
        // How many events the account had before, so that what the change recorded can be told
        // from what was there already.
        self.events_before = match AccountId::read(&account) {
            Ok(id) => self.events_of(&id).await.len(),
            Err(_) => 0,
        };
        let outcome = self.mediator().send(command).await;
        self.broken = Vec::new();
        self.rules_checked = 0;
        if let Err(failure) = &outcome
            && let Some(broken) = broken_by(failure)
        {
            self.broken = broken.to_vec();
        }
        self.signed_in(outcome.map_err(|failure| code_of(&failure).into()));
    }

    // The names of the events the account recorded, all of them or only those since the change.
    async fn events_recorded(&self, address: &str, since_the_change: bool) -> Vec<String> {
        let id = self.the_account_at(address).await.id().clone();
        let skipped = if since_the_change {
            self.events_before
        } else {
            0
        };
        self.events_of(&id)
            .await
            .into_iter()
            .skip(skipped)
            .map(|(_, name, _)| name)
            .collect()
    }
}

#[given(expr = "the application's changing of names")]
async fn the_applications_changing(world: &mut Accounts) {
    world.ensure().await;
    let handler = ChangeNameHandler::new(Arc::new(AggregateRepository::new(
        Arc::clone(&world.keeping().projecting),
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    )));
    let validation = ValidationBehaviour::default();
    validation
        .register_command(ChangeNameValidator)
        .expect("registered");
    let mut mediator = Mediator::default();
    // Validated first, so that a change breaking a rule is refused before a transaction is opened
    // for it.
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(world.unit_of_work()));
    mediator.handle_command(handler).expect("registered");
    world.mediator = Some(mediator);
}

#[given(expr = "the new name is given as one {int} characters long")]
fn a_name_this_long(world: &mut Accounts, length: usize) {
    world.new_name = Some("a".repeat(length));
}

#[given(expr = "the new name is given as {string}")]
fn the_new_name(world: &mut Accounts, name: String) {
    world.new_name = Some(name);
}

#[when(expr = "the reader signed in to the account for {string} changes its name")]
async fn changes_its_name(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.change_name(account).await;
}

#[when(expr = "the reader signed in to that account changes its name")]
async fn changes_that_accounts_name(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.change_name(account).await;
}

#[when(expr = "the reader signed in to the account written as {string} changes its name")]
async fn changes_written_as(world: &mut Accounts, account: String) {
    world.change_name(account).await;
}

#[when(expr = "the reader signed in to an account nobody has changes its name")]
async fn changes_nobodys(world: &mut Accounts) {
    world
        .change_name(AccountId::mint().value().to_owned())
        .await;
}

#[then(expr = "the last thing the account for {string} recorded is its name being changed")]
async fn last_is_the_name(world: &mut Accounts, address: String) {
    let names = world.events_recorded(&address, false).await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("account-name-changed")
    );
}

#[then(expr = "the account for {string} has recorded no change of its name")]
async fn no_change_of_name(world: &mut Accounts, address: String) {
    let names = world.events_recorded(&address, true).await;
    assert!(
        !names.iter().any(|name| name == "account-name-changed"),
        "It recorded one: {names:?}"
    );
}
