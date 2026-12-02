// The steps of asking for a link to set a password, over the world of what keeps accounts: the
// application's mediator, running each asking in a transaction, with asking's handler over the
// accounts, the email queue, the record of emails written, the requests already handled and the
// site's links. Included by the steps of asking to set a password.
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::ask_to_set_password::{
    AskToSetPassword, AskToSetPasswordHandler, AskingToSetPasswordWith,
};
use croquetscores_application::validation_behaviour::ValidationBehaviour;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, a_key};

impl Accounts {
    // From the site's own website, unless the scenario said otherwise, and remembered, so that the
    // same asking can be sent again.
    async fn ask_to_set_password(&mut self, request_id: String, account: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command =
            AskToSetPassword::new(&request_id, &account, "en", &website, Some(self.moment()))
                .expect("an asking");
        self.confirmations.asking = Some((request_id, account));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }
}

#[given(expr = "the application's asking to set a password")]
async fn the_applications_asking(world: &mut Accounts) {
    world.ensure().await;
    let unit_of_work = world.unit_of_work();
    let handler = AskToSetPasswordHandler::new(AskingToSetPasswordWith {
        accounts: Arc::new(AggregateRepository::new(
            Arc::clone(&world.keeping().projecting),
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        )),
        queue: Arc::clone(&world.keeping().queue) as _,
        written: Arc::new(PostgresEmailsWritten::new(Arc::clone(&unit_of_work))),
        handled: Arc::new(PostgresHandledRequests::new(Arc::clone(&unit_of_work))),
        links: world.links(),
    });
    // Validated first, though asking has no rules of its own, so that what stands beside it in the
    // mediator is validated too.
    let validation = ValidationBehaviour::default();
    world.validation = Some(validation.clone());
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(unit_of_work));
    mediator.handle_command(handler).expect("registered");
    world.mediator = Some(mediator);
}

#[given(
    expr = "setting a password has been asked for by the reader signed in to the account for {string}"
)]
#[when(
    expr = "setting a password is asked for by the reader signed in to the account for {string}"
)]
async fn asked_for_the_account_for(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.ask_to_set_password(a_key(), account).await;
}

// Each with a request id of its own, so that each is an asking of its own.
#[given(
    expr = "setting a password has been asked for by the reader signed in to the account for {string} {int} times"
)]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    for _ in 0..times {
        world.ask_to_set_password(a_key(), account.clone()).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

#[then(expr = "nothing has been counted as written to that account")]
async fn nothing_counted(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    let written = world.rows("select written_to from emails_written").await;
    assert!(
        !written.iter().any(|whom| whom.contains(&account)),
        "Something is counted against it: {written:?}"
    );
}

#[when(expr = "setting a password is asked for by the reader signed in to that account")]
async fn asked_for_that_account(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.ask_to_set_password(a_key(), account).await;
}

// An account nobody has, taken hold of, so that what was counted against it can be looked for.
#[when(expr = "setting a password is asked for by the reader signed in to an account nobody has")]
async fn asked_for_nobody(world: &mut Accounts) {
    world.ensure().await;
    let account = AccountId::mint().value().to_owned();
    world.confirmations.held = Some(account.clone());
    world.ask_to_set_password(a_key(), account).await;
}

#[when(
    expr = "setting a password is asked for by the reader signed in to the account written as {string}"
)]
async fn asked_for_written_as(world: &mut Accounts, account: String) {
    world.ensure().await;
    world.ask_to_set_password(a_key(), account).await;
}

#[when(expr = "the same asking to set a password is sent again")]
async fn sent_again(world: &mut Accounts) {
    let (request_id, account) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask_to_set_password(request_id, account).await;
}

#[when(expr = "an asking to set a password is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = AskToSetPassword::new(
        "",
        AccountId::mint().value(),
        "en",
        "croquetscores.com",
        Some(world.moment()),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}
