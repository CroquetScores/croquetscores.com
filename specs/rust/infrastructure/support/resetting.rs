// The steps of asking for a way back in, over the world of what keeps accounts: the application's
// mediator, validating each asking and running it in a transaction, with its handler over the
// accounts, the accounts found by their address, which the scenario can have forget an account
// just after finding it, the email address hasher, the email queue, the record of emails written,
// the requests already handled and the site's links. Included by the steps of asking for a way back
// in.
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::moments::shifted_by;
use croquetscores_application::operations::accounts::accounts_by_address::FindsAccountByAddress;
use croquetscores_application::operations::accounts::reset_password::{
    ResetPassword, ResetPasswordHandler, ResetPasswordValidator, ResettingWith,
};
use croquetscores_application::validation_behaviour::ValidationBehaviour;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, WhileChecking, a_key, done_meanwhile};

// The accounts found by their address, doing what the scenario said the next finding does to the
// account once it is found.
struct Watched {
    read_model: Arc<AccountsByEmailAddress>,
    next: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl FindsAccountByAddress for Watched {
    async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        let found = self.read_model.find(address).await?;
        let next = self.next.lock().expect("what the next does").take();
        if let Some(done) = next {
            done_meanwhile(done).await?;
        }
        Ok(found)
    }
}

impl Accounts {
    // From the site's own website, unless the scenario said otherwise, and remembered, so that the
    // same asking can be sent again.
    async fn ask_for_a_way_back_in(&mut self, request_id: String, address: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command =
            ResetPassword::new(&request_id, &address, "en", &website, Some(self.moment()))
                .expect("an asking");
        // The address whose emails "that email" means.
        self.confirmations.address_in_hand = Some(address.trim().to_owned());
        self.confirmations.asking = Some((request_id, address));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }
}

#[given(expr = "the application's asking for a way back in")]
async fn the_applications_asking(world: &mut Accounts) {
    world.ensure().await;
    let unit_of_work = world.unit_of_work();
    let handler = ResetPasswordHandler::new(ResettingWith {
        accounts: Arc::new(AggregateRepository::new(
            Arc::clone(&world.keeping().projecting),
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        )),
        by_address: Arc::new(Watched {
            read_model: world.by_address(),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
        addresses: Arc::clone(world.hasher.as_ref().expect("a hasher"))
            as Arc<dyn EmailAddressHasher>,
        queue: Arc::clone(&world.keeping().queue) as _,
        written: Arc::new(PostgresEmailsWritten::new(Arc::clone(&unit_of_work))),
        handled: Arc::new(PostgresHandledRequests::new(Arc::clone(&unit_of_work))),
        links: world.links(),
    });
    let validation = ValidationBehaviour::default();
    validation
        .register_command(ResetPasswordValidator)
        .expect("registered");
    world.validation = Some(validation.clone());
    let mut mediator = Mediator::default();
    // Validated first, so that an asking breaking a rule is refused before a transaction is opened
    // for it.
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(unit_of_work));
    mediator.handle_command(handler).expect("registered");
    world.mediator = Some(mediator);
}

// Written a few minutes ago, so that they are inside the hour whatever the scenario's moment is,
// and counted by the address's keyed hash, as an address with no account is.
#[given(expr = "{string} has been written to {int} times in the last hour")]
async fn written_to(world: &mut Accounts, address: String, times: usize) {
    let whom = WrittenTo::EmailAddressHash(world.hash(&address));
    let at = shifted_by(world.moment(), -5 * 60 * 1000);
    let written = PostgresEmailsWritten::new(world.unit_of_work());
    for _ in 0..times {
        world
            .request(|| async { written.record(&whom, "Email.RegisterInstead", at).await })
            .await
            .expect("recorded");
    }
}

#[given(expr = "the account for {string} is forgotten just after it is found by its address")]
async fn forgotten_just_after(world: &mut Accounts, address: String) {
    let done = world
        .changed_later(&address, |account, at| account.forget(at))
        .await;
    *world
        .confirmations
        .address_finding
        .0
        .lock()
        .expect("what the next does") = Some(done);
}

#[given(expr = "a way back in is asked for {string}")]
#[when(expr = "a way back in is asked for {string}")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.ask_for_a_way_back_in(a_key(), address).await;
}

// Each with a request id of its own, so that each is an asking of its own.
#[given(expr = "a way back in has been asked for {string} {int} times")]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        world.ask_for_a_way_back_in(a_key(), address.clone()).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

#[when(expr = "the same asking is sent again")]
async fn sent_again(world: &mut Accounts) {
    let (request_id, address) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask_for_a_way_back_in(request_id, address).await;
}

#[when(expr = "an asking for a way back in is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = ResetPassword::new(
        "",
        "someone@example.com",
        "en",
        "croquetscores.com",
        Some(world.moment()),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

#[then(expr = "nothing of the kind {string} is queued")]
async fn nothing_of_the_kind(world: &mut Accounts, kind: String) {
    let emails = world.emails().await;
    assert!(
        !emails.iter().any(|email| email.kind == kind),
        "One is queued: {emails:?}"
    );
}

#[then(expr = "the two askings answer the same")]
fn the_two_answer_the_same(world: &mut Accounts) {
    let last: Vec<_> = world.outcomes.iter().rev().take(2).collect();
    assert_eq!(last.len(), 2, "{} answers came back.", last.len());
    assert_eq!(last[0], last[1]);
}
