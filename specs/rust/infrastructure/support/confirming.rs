// The steps of confirming an account's email address, and of asking what a link to confirm one is
// worth, over the world of what keeps accounts and registering's steps: confirming's handler, and
// asking's, are put in the mediator registering stood up, beside registering's, over the same
// accounts, links and validation, with a password hasher, the requests already handled, the unit of
// work for the transactions confirming runs and asking is asked in, and a breached password check
// the scenario fills. The link is read out of the email the queue holds, as a reader reads it out
// of their mail. Included by the steps of confirming and of asking.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::links::LinkPurpose;
use croquetscores_application::moments::{AN_HOUR, shifted_by};
use croquetscores_application::operations::accounts::confirm_email_address::{
    ConfirmEmailAddress, ConfirmEmailAddressHandler, ConfirmEmailAddressValidator, ConfirmingWith,
};
use croquetscores_application::operations::accounts::what_a_confirmation_link_is_worth::{
    WhatAConfirmationLinkIsWorth, WhatAConfirmationLinkIsWorthHandler,
};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::transactions::Transactions;
use croquetscores_application::validation_behaviour::broken_by;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::argon2_password_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Building, Pairing, Store, code_of, wait_for_the_other};

// The accounts confirming keeps, whose loads are taken in pairs once the scenario says so.
pub struct Paired {
    pub store: Arc<ProjectingEventStore<Store>>,
    pub pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}

#[async_trait]
impl EventStore for Paired {
    type Event = Event;

    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    async fn get_events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        let pairing = self.pairing.lock().expect("the pairing").clone();
        if let Some(pairing) = pairing
            && pairing
                .left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok()
        {
            wait_for_the_other(&pairing.barrier).await?;
        }
        self.store.get_events(stream).await
    }
}

// Ten days, which an altered link is moved back by.
const TEN_DAYS: i64 = 10 * 24 * AN_HOUR;

// `link` with what it carries changed and its signature left alone, which is what a link somebody
// has tampered with looks like. What is changed is the moment it stops working, moved ten days
// back, and the rest is left readable: scrambling a character instead would leave something that
// reads as nothing, refused whether or not its signature was ever looked at. Back rather than
// forward, so that the altered link is stale as well as altered, and a scenario about one being
// refused whatever its age would not pass against a check that never looked at its age.
fn altered(link: &str) -> String {
    let (before, carried) = link.split_once("link=").expect("a link");
    let (body, signature) = carried
        .split_once('.')
        .expect("a link that carries something");
    let decoded = String::from_utf8(URL_SAFE_NO_PAD.decode(body).expect("base64")).expect("text");
    let parts: Vec<&str> = decoded.split('.').collect();
    let until: i64 = parts[2].parse().expect("a moment");
    let changed = [parts[0], parts[1], &(until - TEN_DAYS).to_string()].join(".");
    format!(
        "{before}link={}.{signature}",
        URL_SAFE_NO_PAD.encode(changed)
    )
}

impl Accounts {
    fn address_in_hand(&self) -> String {
        self.confirmations
            .address_in_hand
            .clone()
            .expect("No address has been registered.")
    }

    // The link in the `nth` email queued for `address`, counting from one, or in the one queued
    // last where no `nth` is named, since "that email" is the one just sent.
    pub async fn link_emailed_to(&self, address: &str, nth: Option<usize>) -> String {
        let waiting: Vec<_> = self
            .emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect();
        let email = nth
            .map_or_else(|| waiting.last(), |nth| waiting.get(nth - 1))
            .unwrap_or_else(|| panic!("{} emails are queued for {address}.", waiting.len()));
        email.link.clone().expect("The email carries no link.")
    }

    // A confirmation of `link` carrying, until the scenario says otherwise, a name and a password
    // that break no rule, so that a scenario about links stays about links.
    fn build(&mut self, link: String) {
        if let Some(built) = self.confirmations.building.take() {
            self.confirmations.built.push(built);
        }
        self.confirmations.building = Some(Building {
            request_id: crate::accounts::a_key(),
            link,
            name: "Sam Someone".to_owned(),
            password: "correct horse battery staple".to_owned(),
            password_confirmation: "correct horse battery staple".to_owned(),
        });
    }

    fn being_built(&mut self) -> &mut Building {
        self.confirmations
            .building
            .as_mut()
            .expect("The scenario is building no confirmation.")
    }

    // Submitted, and whatever came of it kept for the scenario to look at: most of these scenarios
    // are about how it is refused.
    async fn submit(&mut self) {
        let command = self.command();
        let outcome = self.mediator().send(command).await;
        self.answered(outcome);
    }

    fn answered(&mut self, outcome: Result<(), Failure>) {
        self.broken = Vec::new();
        self.rules_checked = 0;
        let answer = match outcome {
            Ok(()) => None,
            Err(failure) => {
                if let Some(broken) = broken_by(&failure) {
                    self.broken = broken.to_vec();
                }
                Some(code_of(&failure))
            }
        };
        self.failure.clone_from(&answer);
        self.confirmations.outcomes.push(answer);
    }

    fn command(&mut self) -> ConfirmEmailAddress {
        let building = self.being_built().clone();
        self.command_of(&building)
    }

    fn command_of(&self, building: &Building) -> ConfirmEmailAddress {
        ConfirmEmailAddress::new(
            &building.request_id,
            &building.link,
            &building.name,
            &building.password,
            &building.password_confirmation,
            Some(self.moment()),
        )
        .expect("a confirmation")
    }

    async fn confirmed_account_for(&self, address: &str) -> Account {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
    }
}

// Standing it up ----------------------------------------------------------------------------

#[given(expr = "the application's confirming")]
fn the_applications_confirming(world: &mut Accounts) {
    let unit_of_work = world.unit_of_work();
    let accounts = Arc::new(AggregateRepository::new(
        Paired {
            store: Arc::clone(&world.keeping().projecting),
            pairing: Arc::clone(&world.confirmations.pairing),
        },
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ));
    let worth = WhatAConfirmationLinkIsWorthHandler::new(Arc::clone(&accounts), world.links());
    let handler = ConfirmEmailAddressHandler::new(ConfirmingWith {
        accounts,
        links: world.links(),
        passwords: Arc::new(Argon2PasswordHasher::over(Arc::new(Argon2id::default()))),
        handled: Arc::new(PostgresHandledRequests::new(Arc::clone(&unit_of_work))),
        transactions: Arc::clone(&unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    world
        .validation
        .as_ref()
        .expect("The application's registering has not been stood up.")
        .register_command(ConfirmEmailAddressValidator)
        .expect("registered");
    let mediator = world
        .mediator
        .as_mut()
        .expect("The application's registering has not been stood up.");
    mediator.handle_command(handler).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(unit_of_work));
    mediator.handle_query(worth).expect("registered");
}

// What registering left to be confirmed ------------------------------------------------------

// Registered, and its email queued, which is what a confirmation is built from. Its own request
// id, so that registering twice is twice.
#[given(expr = "a registration for {string} is sent an email")]
async fn a_registration_is_sent_an_email(world: &mut Accounts, address: String) {
    world.confirmations.address_in_hand = Some(address.clone());
    world.write(&address);
    world.send(world.registrations.len() - 1).await;
    assert_eq!(world.failure, None, "Registering was refused.");
}

#[given(expr = "{string} is known to have been breached")]
fn known_to_have_been_breached(world: &mut Accounts, password: String) {
    world
        .breaches
        .known
        .lock()
        .expect("what it knows")
        .push(password);
}

#[given(expr = "the breached password check answers only once it has been asked twice")]
fn answers_once_asked_twice(world: &mut Accounts) {
    *world.breaches.held.lock().expect("what holds it") =
        Some(Arc::new(tokio::sync::Barrier::new(2)));
}

#[given(expr = "the two confirmations read the account together")]
#[given(expr = "the two settings read the account together")]
fn read_together(world: &mut Accounts) {
    *world.confirmations.pairing.lock().expect("the pairing") = Some(Arc::new(Pairing {
        barrier: tokio::sync::Barrier::new(2),
        left: AtomicUsize::new(4),
    }));
}

#[given(expr = "the account for {string} has been forgotten")]
async fn has_been_forgotten(world: &mut Accounts, address: String) {
    let account = world.confirmed_account_for(&address).await;
    world.account = Some(account);
    world.change(|account, at| account.forget(at)).await;
}

// The link the scenario has hold of -----------------------------------------------------------

#[given(expr = "the link in that email is altered")]
async fn the_link_is_altered(world: &mut Accounts) {
    let link = world.link_emailed_to(&world.address_in_hand(), None).await;
    world.confirmations.link_in_hand = Some(altered(&link));
}

// A day, like the link registering sends: how long it works is not what the scenario using it is
// about, only what it is for.
#[given(expr = "a link to confirm forgetting the account for {string}")]
async fn a_link_to_forget(world: &mut Accounts, address: String) {
    let id = world.confirmed_account_for(&address).await.id().clone();
    let until = shifted_by(world.moment(), 24 * AN_HOUR);
    let link = world
        .links()
        .make(
            Website::CroquetScores,
            LinkPurpose::ConfirmForgetting,
            &id,
            until,
            None,
        )
        .expect("a link");
    world.confirmations.link_in_hand = Some(link);
}

// The first emailed there, as "the second link" names the next.
#[given(expr = "the link emailed to {string} is taken out of it")]
async fn the_link_is_taken_out(world: &mut Accounts, address: String) {
    let link = world.link_emailed_to(&address, Some(1)).await;
    world.confirmations.link_in_hand = Some(link);
}

// Asking what it is worth -------------------------------------------------------------------------

#[given(expr = "what that link is worth has been asked")]
#[when(expr = "what that link is worth is asked")]
async fn what_it_is_worth(world: &mut Accounts) {
    let link = world
        .confirmations
        .link_in_hand
        .clone()
        .expect("The scenario has hold of no link.");
    let query = WhatAConfirmationLinkIsWorth {
        link,
        followed_at: world.moment(),
    };
    let worth = world.mediator().query(query).await.expect("an answer");
    world.confirmations.worths.push(worth.code().to_owned());
}

#[then(expr = "the link is worth {string}")]
fn the_link_is_worth(world: &mut Accounts, worth: String) {
    assert_eq!(
        world.confirmations.worths.last().map(String::as_str),
        Some(worth.as_str())
    );
}

#[then(expr = "both askings answer the same")]
fn both_answer_the_same(world: &mut Accounts) {
    let worths = &world.confirmations.worths;
    assert_eq!(worths.len(), 2, "{} answers came back.", worths.len());
    assert_eq!(worths[0], worths[1]);
}

// Building one ---------------------------------------------------------------------------------

#[given(expr = "a confirmation with the link in that email")]
async fn with_the_link_in_that_email(world: &mut Accounts) {
    let link = world.link_emailed_to(&world.address_in_hand(), None).await;
    world.build(link);
}

#[given(expr = "a confirmation with the link in the first email")]
async fn with_the_link_in_the_first_email(world: &mut Accounts) {
    let link = world
        .link_emailed_to(&world.address_in_hand(), Some(1))
        .await;
    world.build(link);
}

#[given(expr = "a confirmation with that link")]
fn with_that_link(world: &mut Accounts) {
    let link = world
        .confirmations
        .link_in_hand
        .clone()
        .expect("The scenario has hold of no link.");
    world.build(link);
}

#[given(expr = "another confirmation with the same link")]
fn another_with_the_same_link(world: &mut Accounts) {
    let link = world.being_built().link.clone();
    world.build(link);
}

#[given(expr = "the name given as {string}")]
fn the_name_given_as(world: &mut Accounts, name: String) {
    world.being_built().name = name;
}

#[given(expr = "the password given as {string}")]
fn the_password_given_as(world: &mut Accounts, password: String) {
    world.being_built().password = password;
}

#[given(expr = "the password confirmed as {string}")]
fn the_password_confirmed_as(world: &mut Accounts, password: String) {
    world.being_built().password_confirmation = password;
}

// Submitting it ---------------------------------------------------------------------------------

// The same confirmation again carries the id it carried the first time: a retry, not a second
// submission.
#[given(expr = "the confirmation has been submitted")]
#[when(expr = "the confirmation is submitted")]
#[when(expr = "the confirmation is submitted again with the same request id")]
async fn the_confirmation_is_submitted(world: &mut Accounts) {
    world.submit().await;
}

// Each in a request of its own, both underway at once, carrying the same request id.
#[when(expr = "the confirmation is submitted twice at once")]
async fn submitted_twice_at_once(world: &mut Accounts) {
    let (first, second) = (world.command(), world.command());
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.send(first), mediator.send(second));
    world.answered(first);
    world.answered(second);
}

// The last two built, each in a request of its own with its own request id, both underway at once.
#[when(expr = "the two confirmations are submitted at once")]
async fn the_two_at_once(world: &mut Accounts) {
    let earlier = world
        .confirmations
        .built
        .last()
        .cloned()
        .expect("Only one confirmation has been built.");
    let (first, second) = (world.command_of(&earlier), world.command());
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.send(first), mediator.send(second));
    world.answered(first);
    world.answered(second);
    // Where the shared step that one of them is refused reads.
    world.outcomes = world.confirmations.outcomes.clone();
}

// Forgets what the check has been asked, so that a scenario about a second submission can say what
// that submission asked rather than what the two of them asked between them.
#[given(expr = "what the breached password check was asked is forgotten")]
#[when(expr = "what the breached password check was asked is forgotten")]
fn what_was_asked_is_forgotten(world: &mut Accounts) {
    world
        .breaches
        .asked
        .lock()
        .expect("what it was asked")
        .clear();
}

// What became of it -----------------------------------------------------------------------------

#[then(expr = "the two confirmations answer the same")]
fn the_two_answer_the_same(world: &mut Accounts) {
    let outcomes = &world.confirmations.outcomes;
    assert_eq!(outcomes.len(), 2, "{} answers came back.", outcomes.len());
    assert_eq!(outcomes[0], outcomes[1]);
}

#[then(expr = "neither confirmation was refused")]
fn neither_was_refused(world: &mut Accounts) {
    assert_eq!(world.confirmations.outcomes, [None, None]);
}

#[then(expr = "the other was not refused")]
fn the_other_was_not_refused(world: &mut Accounts) {
    let outcomes = &world.confirmations.outcomes;
    assert_eq!(outcomes.len(), 2, "{} answers came back.", outcomes.len());
    assert_eq!(
        outcomes.iter().filter(|outcome| outcome.is_none()).count(),
        1,
        "They answered {outcomes:?}."
    );
}

#[then(expr = "nothing was asked of the breached password check")]
fn nothing_was_asked(world: &mut Accounts) {
    let asked = world.breaches.asked.lock().expect("what it was asked");
    assert!(asked.is_empty(), "It was asked {} times.", asked.len());
}

#[then(expr = "the account for {string} is confirmed")]
async fn is_confirmed(world: &mut Accounts, address: String) {
    assert!(
        world.confirmed_account_for(&address).await.confirmed(),
        "It is not confirmed."
    );
}

#[then(expr = "the account for {string} is called {string}")]
async fn is_called(world: &mut Accounts, address: String, name: String) {
    let account = world.confirmed_account_for(&address).await;
    assert_eq!(
        account.name().map(|name| name.as_str()),
        Some(name.as_str())
    );
}

// Looked for in the events as they are kept, and in the account as it reads back, opened: the
// events seal what is personal, so a password kept as itself would be sealed out of sight of the
// first look, and only the second would find it.
#[then(expr = "nothing kept for the account contains {string}")]
async fn nothing_kept_contains(world: &mut Accounts, text: String) {
    let account = world.confirmed_account_for(&world.address_in_hand()).await;
    for (_, _, data) in world.events_of(account.id()).await {
        assert!(
            !data.to_string().contains(&text),
            "An event holds it: {data}"
        );
    }
    let hash = account.password_hash().expect("a password hash");
    assert!(
        !hash.contains(&text),
        "The password is kept as it was typed."
    );
}
