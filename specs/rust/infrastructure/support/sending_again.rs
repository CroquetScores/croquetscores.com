// The steps of sending the link to confirm an email address again, over the world of what keeps
// accounts and registering's steps: its handler is put in the mediator registering stands up, over
// the same accounts, queue, record of emails written, requests already handled and links, so that
// confirming, stood up beside it, reads the links it sends. Included by the steps of sending the
// link again.
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::operations::accounts::send_confirmation_link_again::{
    SendConfirmationLinkAgain, SendConfirmationLinkAgainHandler, SendingAgainWith,
};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use cucumber::{given, when};

use crate::accounts::{Accounts, a_key};
use crate::registering::the_applications_registering;

impl Accounts {
    async fn id_for(&self, address: &str) -> String {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
            .id()
            .value()
            .to_owned()
    }

    // From the site's own website, unless the scenario said otherwise.
    async fn ask(&mut self, request_id: String, account: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = SendConfirmationLinkAgain::new(
            &request_id,
            &account,
            "en",
            &website,
            Some(self.moment()),
        )
        .expect("an asking");
        self.confirmations.asking = Some((request_id, account));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }

    // Asked for the account at `address`, which is the address whose emails "that email" then
    // means, with a request id of its own.
    async fn ask_for(&mut self, address: &str) {
        self.confirmations.address_in_hand = Some(address.to_owned());
        let account = self.id_for(address).await;
        self.ask(a_key(), account).await;
    }
}

#[given(expr = "the application's sending of the confirmation link again")]
async fn the_applications_sending_again(world: &mut Accounts) {
    the_applications_registering(world).await;
    let unit_of_work = world.unit_of_work();
    let handler = SendConfirmationLinkAgainHandler::new(SendingAgainWith {
        accounts: Arc::new(AggregateRepository::new(
            Arc::clone(&world.keeping().projecting),
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        )),
        queue: Arc::clone(&world.keeping().queue) as _,
        written: Arc::new(PostgresEmailsWritten::new(Arc::clone(&unit_of_work))),
        handled: Arc::new(PostgresHandledRequests::new(unit_of_work)),
        links: world.links(),
    });
    world
        .mediator
        .as_mut()
        .expect("The application's registering has not been stood up.")
        .handle_command(handler)
        .expect("registered");
}

#[given(expr = "sending the link again is asked for the account for {string}")]
#[when(expr = "sending the link again is asked for the account for {string}")]
async fn asked_for_the_account_for(world: &mut Accounts, address: String) {
    world.ask_for(&address).await;
}

#[given(expr = "the asking is from {string}")]
fn the_asking_is_from(world: &mut Accounts, website: String) {
    world.confirmations.asking_from = Some(website);
}

#[when(expr = "sending the link again is asked for an account nobody has")]
async fn asked_for_nobody(world: &mut Accounts) {
    world.ensure().await;
    world
        .ask(a_key(), AccountId::mint().value().to_owned())
        .await;
}

#[when(expr = "sending the link again is asked for the account written as {string}")]
async fn asked_for_written_as(world: &mut Accounts, account: String) {
    world.ensure().await;
    world.ask(a_key(), account).await;
}

#[when(expr = "an asking is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = SendConfirmationLinkAgain::new(
        "",
        AccountId::mint().value(),
        "en",
        "croquetscores.com",
        Some(world.moment()),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

// Each with a request id of its own, so that each is an asking of its own.
#[given(expr = "sending the link again has been asked for the account for {string} {int} times")]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        world.ask_for(&address).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

#[given(expr = "the account for {string} is taken hold of")]
async fn taken_hold_of(world: &mut Accounts, address: String) {
    world.confirmations.held = Some(world.id_for(&address).await);
}

#[when(expr = "sending the link again is asked for that account")]
async fn asked_for_that_account(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.ask(a_key(), account).await;
}

#[when(expr = "it is asked again with the same request id")]
async fn asked_again(world: &mut Accounts) {
    let (request_id, account) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask(request_id, account).await;
}
