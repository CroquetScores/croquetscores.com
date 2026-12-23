//! The steps of confirming an account's email address, and of asking what a link to confirm one is
//! worth, over the world of the application's features about accounts and registering's steps:
//! confirming's handler, and asking's, are put in the mediator registering is stood up in. The link
//! is read out of the email the queue holds, as a reader reads it out of their mail. Included by
//! the steps of confirming and of asking.
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::moments::{AN_HOUR, shifted_by};
use croquetscores_application::operations::accounts::registering::confirm_email_address::ConfirmEmailAddress;
use croquetscores_application::operations::accounts::registering::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorth;
use croquetscores_application::ports::links::LinkPurpose;
use croquetscores_domain::accounts::account::Account;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Building, Pairing, a_key, code_of};

/// Ten days, which an altered link is moved back by.
const TEN_DAYS: i64 = 10 * 24 * AN_HOUR;

/// `link` with what it carries changed and its signature left alone, which is what a link somebody
/// has tampered with looks like. What is changed is the moment it stops working, moved ten days
/// back, and the rest is left readable: scrambling a character instead would leave something that
/// reads as nothing, refused whether or not its signature was ever looked at. Back rather than
/// forward, so that the altered link is stale as well as altered, and a scenario about one being
/// refused whatever its age would not pass against a check that never looked at its age.
///
/// # Panics
///
/// Where `link` is not one the site makes: it carries nothing, or what it carries is not text in
/// base64 with a moment it stops working as its third part, or that moment cannot be moved back
/// ten days.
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
    /// The address the scenario registered.
    ///
    /// # Panics
    ///
    /// Where no address has been registered.
    fn address_in_hand(&self) -> String {
        self.confirmations
            .address_in_hand
            .clone()
            .expect("No address has been registered.")
    }

    /// The link in the `nth` email queued for `address`, counting from one, or in the one queued
    /// last where no `nth` is named, since "that email" is the one just sent.
    ///
    /// # Panics
    ///
    /// Where fewer than `nth` emails are queued for `address`, or none where no `nth` is named,
    /// `nth` is nought, the email carries no link, or the queue cannot be read.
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

    /// A confirmation of `link` carrying, until the scenario says otherwise, a name and a password
    /// that break no rule, so that a scenario about links stays about links.
    fn build(&mut self, link: String) {
        if let Some(built) = self.confirmations.building.take() {
            self.confirmations.built.push(built);
        }
        self.confirmations.building = Some(Building {
            request_id: a_key(),
            link,
            name: "Sam Someone".to_owned(),
            password: "correct horse battery staple".to_owned(),
            password_confirmation: "correct horse battery staple".to_owned(),
        });
    }

    /// The confirmation the scenario is building.
    ///
    /// # Panics
    ///
    /// Where the scenario is building no confirmation.
    fn being_built(&mut self) -> &mut Building {
        self.confirmations
            .building
            .as_mut()
            .expect("The scenario is building no confirmation.")
    }

    /// Submitted, and whatever came of it kept for the scenario to look at: most of these scenarios
    /// are about how it is refused.
    ///
    /// # Panics
    ///
    /// Where the scenario is building no confirmation, it carries a blank request id, no part of
    /// the application has been stood up, or sending it panics, as `Mediator::send` says.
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

    /// The confirmation being built, as it is sent.
    ///
    /// # Panics
    ///
    /// Where the scenario is building no confirmation, or it carries a blank request id.
    fn command(&mut self) -> ConfirmEmailAddress {
        let building = self.being_built().clone();
        self.command_of(&building)
    }

    /// `building`, as it is sent.
    ///
    /// # Panics
    ///
    /// Where `building` carries a blank request id.
    fn command_of(&self, building: &Building) -> ConfirmEmailAddress {
        ConfirmEmailAddress::new(
            &building.request_id,
            &building.link,
            &building.name,
            &building.password,
            &building.password_confirmation,
            self.moment(),
        )
        .expect("a confirmation")
    }

    /// The account at `address`, read back.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or reading it fails.
    async fn confirmed_account_for(&self, address: &str) -> Account {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
    }
}

// What registering left to be confirmed ------------------------------------------------------

// Registered, and its email queued, which is what a confirmation is built from. Its own request
// id, so that registering twice is twice.
/// Registers `address`, and keeps it in hand.
///
/// # Panics
///
/// Where registering is refused, or sending it panics, as `Accounts::send` says.
#[given(expr = "a registration for {string} is sent an email")]
async fn a_registration_is_sent_an_email(world: &mut Accounts, address: String) {
    world.confirmations.address_in_hand = Some(address.clone());
    world.write(&address);
    world.send(world.registrations.len() - 1).await;
    assert_eq!(world.failure, None, "Registering was refused.");
}

/// Tells the breached password check `password` has been breached.
///
/// # Panics
///
/// Where a lock on what the check knows has been poisoned.
#[given(expr = "{string} is known to have been breached")]
fn known_to_have_been_breached(world: &mut Accounts, password: String) {
    world
        .breaches
        .known
        .lock()
        .expect("what it knows")
        .push(password);
}

/// Holds the breached password check's answer until it has been asked twice.
///
/// # Panics
///
/// Where a lock on what holds the check has been poisoned.
#[given(expr = "the breached password check answers only once it has been asked twice")]
fn answers_once_asked_twice(world: &mut Accounts) {
    *world.breaches.held.lock().expect("what holds it") =
        Some(Arc::new(tokio::sync::Barrier::new(2)));
}

/// Makes the next two requests read the account together.
///
/// # Panics
///
/// Where a lock on the pairing has been poisoned.
#[given(expr = "the two confirmations read the account together")]
#[given(expr = "the two settings read the account together")]
fn read_together(world: &mut Accounts) {
    *world.confirmations.pairing.lock().expect("the pairing") = Some(Arc::new(Pairing {
        barrier: tokio::sync::Barrier::new(2),
        left: AtomicUsize::new(4),
    }));
}

/// Forgets the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, or reading it fails. Otherwise never in practice: only
/// where `Account::forget` does, and it says why it does not.
#[given(expr = "the account for {string} has been forgotten")]
async fn has_been_forgotten(world: &mut Accounts, address: String) {
    let account = world.confirmed_account_for(&address).await;
    world.account = Some(account);
    world.change(Account::forget).await;
}

// The link the scenario has hold of -----------------------------------------------------------

/// Takes hold of the link in the email last sent to the address in hand, altered.
///
/// # Panics
///
/// Where no address has been registered, no email carrying a link is queued for it, or the link
/// is not one the site makes, as `altered` says.
#[given(expr = "the link in that email is altered")]
async fn the_link_is_altered(world: &mut Accounts) {
    let link = world.link_emailed_to(&world.address_in_hand(), None).await;
    world.confirmations.link_in_hand = Some(altered(&link));
}

// The link the scenario already has hold of, altered as the one in an email is above: for a link
// that was not taken out of the email "that email" means.
/// Alters the link the scenario has hold of.
///
/// # Panics
///
/// Where the scenario has hold of no link, or it is not one the site makes, as `altered` says.
#[given(expr = "that link is altered")]
fn that_link_is_altered(world: &mut Accounts) {
    let link = world
        .confirmations
        .link_in_hand
        .clone()
        .expect("The scenario has hold of no link.");
    world.confirmations.link_in_hand = Some(altered(&link));
}

// A day, like the link registering sends: how long it works is not what the scenario using it is
// about, only what it is for.
/// Takes hold of a link to confirm forgetting the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, or no part of the application that makes links has
/// been stood up.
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

/// The first emailed there, as "the second link" names the next.
///
/// # Panics
///
/// Where no email is queued for `address`, or the first carries no link.
#[given(expr = "the link emailed to {string} is taken out of it")]
async fn the_link_is_taken_out(world: &mut Accounts, address: String) {
    let link = world.link_emailed_to(&address, Some(1)).await;
    world.confirmations.link_in_hand = Some(link);
}

// Asking what it is worth -------------------------------------------------------------------------

/// Asks what the link in hand is worth.
///
/// # Panics
///
/// Where the scenario has hold of no link, no part of the application has been stood up, or
/// asking fails or panics, as `Mediator::query` says.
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

/// Checks the last asking answered that the link is worth `worth`.
///
/// # Panics
///
/// Where it answered another worth, or nothing has been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the link is worth {string}")]
fn the_link_is_worth(world: &mut Accounts, worth: String) {
    assert_eq!(
        world.confirmations.worths.last().map(String::as_str),
        Some(worth.as_str())
    );
}

/// Checks the two askings answered the same.
///
/// # Panics
///
/// Where they did not, or other than two answers came back.
#[then(expr = "both askings answer the same")]
fn both_answer_the_same(world: &mut Accounts) {
    let worths = &world.confirmations.worths;
    assert_eq!(worths.len(), 2, "{} answers came back.", worths.len());
    assert_eq!(worths[0], worths[1]);
}

// Building one ---------------------------------------------------------------------------------

/// Builds a confirmation with the link in the email last sent to the address in hand.
///
/// # Panics
///
/// Where no address has been registered, or no email carrying a link is queued for it.
#[given(expr = "a confirmation with the link in that email")]
async fn with_the_link_in_that_email(world: &mut Accounts) {
    let link = world.link_emailed_to(&world.address_in_hand(), None).await;
    world.build(link);
}

/// Builds a confirmation with the link in the first email sent to the address in hand.
///
/// # Panics
///
/// Where no address has been registered, or no email carrying a link is queued for it.
#[given(expr = "a confirmation with the link in the first email")]
async fn with_the_link_in_the_first_email(world: &mut Accounts) {
    let link = world
        .link_emailed_to(&world.address_in_hand(), Some(1))
        .await;
    world.build(link);
}

/// Builds a confirmation with the link the scenario has hold of.
///
/// # Panics
///
/// Where the scenario has hold of no link.
#[given(expr = "a confirmation with that link")]
fn with_that_link(world: &mut Accounts) {
    let link = world
        .confirmations
        .link_in_hand
        .clone()
        .expect("The scenario has hold of no link.");
    world.build(link);
}

/// Builds another confirmation with the link of the one being built.
///
/// # Panics
///
/// Where the scenario is building no confirmation.
#[given(expr = "another confirmation with the same link")]
fn another_with_the_same_link(world: &mut Accounts) {
    let link = world.being_built().link.clone();
    world.build(link);
}

/// Gives `name` in the confirmation being built.
///
/// # Panics
///
/// Where the scenario is building no confirmation.
#[given(expr = "the name given as {string}")]
fn the_name_given_as(world: &mut Accounts, name: String) {
    world.being_built().name = name;
}

/// Gives `password` in the confirmation being built.
///
/// # Panics
///
/// Where the scenario is building no confirmation.
#[given(expr = "the password given as {string}")]
fn the_password_given_as(world: &mut Accounts, password: String) {
    world.being_built().password = password;
}

/// Confirms the password as `password` in the confirmation being built.
///
/// # Panics
///
/// Where the scenario is building no confirmation.
#[given(expr = "the password confirmed as {string}")]
fn the_password_confirmed_as(world: &mut Accounts, password: String) {
    world.being_built().password_confirmation = password;
}

/// An id something else was sent with, carried as the form's own would be: the id is whatever the
/// address the form was sent to says.
///
/// # Panics
///
/// Where nothing has been registered, or the scenario is building no confirmation.
#[given(expr = "the confirmation carries the request id of that registration")]
fn carries_the_registrations_id(world: &mut Accounts) {
    let (request_id, _) = world
        .registrations
        .last()
        .cloned()
        .expect("Nothing has been registered.");
    world.being_built().request_id = request_id;
}

/// Makes the confirmation being built carry the request id of the one built before it.
///
/// # Panics
///
/// Where no confirmation was built before it, or the scenario is building none.
#[given(expr = "the confirmation carries the request id of the confirmation before it")]
fn carries_the_id_of_the_one_before(world: &mut Accounts) {
    let request_id = world
        .confirmations
        .built
        .last()
        .map(|before| before.request_id.clone())
        .expect("No confirmation was built before it.");
    world.being_built().request_id = request_id;
}

// Submitting it ---------------------------------------------------------------------------------

// The same confirmation again carries the id it carried the first time: a retry, not a second
// submission.
/// Submits the confirmation being built.
///
/// # Panics
///
/// Where submitting it panics, as `Accounts::submit` says.
#[given(expr = "the confirmation has been submitted")]
#[when(expr = "the confirmation is submitted")]
#[when(expr = "the confirmation is submitted again with the same request id")]
async fn the_confirmation_is_submitted(world: &mut Accounts) {
    world.submit().await;
}

// Each in a request of its own, both underway at once, carrying the same request id.
/// Submits the confirmation being built twice at once.
///
/// # Panics
///
/// Where the scenario is building no confirmation, it carries a blank request id, no part of the
/// application has been stood up, or sending either panics, as `Mediator::send` says.
#[when(expr = "the confirmation is submitted twice at once")]
async fn submitted_twice_at_once(world: &mut Accounts) {
    let (first, second) = (world.command(), world.command());
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.send(first), mediator.send(second));
    world.answered(first);
    world.answered(second);
}

// The last two built, each in a request of its own with its own request id, both underway at once.
/// Submits the last two confirmations built at once.
///
/// # Panics
///
/// Where only one confirmation has been built, either carries a blank request id, no part of the
/// application has been stood up, or sending either panics, as `Mediator::send` says.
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
    world.outcomes.clone_from(&world.confirmations.outcomes);
}

/// Forgets what the check has been asked, so that a scenario about a second submission can say what
/// that submission asked rather than what the two of them asked between them.
///
/// # Panics
///
/// Where a lock on what the check was asked has been poisoned.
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

/// Checks the two confirmations answered the same.
///
/// # Panics
///
/// Where they did not, or other than two answers came back.
#[then(expr = "the two confirmations answer the same")]
fn the_two_answer_the_same(world: &mut Accounts) {
    let outcomes = &world.confirmations.outcomes;
    assert_eq!(outcomes.len(), 2, "{} answers came back.", outcomes.len());
    assert_eq!(outcomes[0], outcomes[1]);
}

/// Checks neither of the two confirmations was refused.
///
/// # Panics
///
/// Where one was, or other than two answers came back.
#[then(expr = "neither confirmation was refused")]
fn neither_was_refused(world: &mut Accounts) {
    assert_eq!(world.confirmations.outcomes, [None, None]);
}

/// Checks exactly one of the two confirmations was not refused.
///
/// # Panics
///
/// Where both or neither were, or other than two answers came back.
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

/// Checks nothing was asked of the breached password check.
///
/// # Panics
///
/// Where it was asked, or a lock on what it was asked has been poisoned.
#[then(expr = "nothing was asked of the breached password check")]
fn nothing_was_asked(world: &mut Accounts) {
    let asked = world.breaches.asked.lock().expect("what it was asked");
    assert!(asked.is_empty(), "It was asked {} times.", asked.len());
}

/// Checks the account at `address` is confirmed.
///
/// # Panics
///
/// Where it is not, there is no account at `address`, or reading it fails.
#[then(expr = "the account for {string} is confirmed")]
async fn is_confirmed(world: &mut Accounts, address: String) {
    assert!(
        world.confirmed_account_for(&address).await.confirmed(),
        "It is not confirmed."
    );
}

/// Checks the account at `address` is called `name`.
///
/// # Panics
///
/// Where it is called something else or nothing, there is no account at `address`, or reading it
/// fails.
#[then(expr = "the account for {string} is called {string}")]
async fn is_called(world: &mut Accounts, address: String, name: String) {
    let account = world.confirmed_account_for(&address).await;
    assert_eq!(account.name().map(PersonName::as_str), Some(name.as_str()));
}

// Looked for in the events as they are kept, and in the account as it reads back, opened: the
// events seal what is personal, so a password kept as itself would be sealed out of sight of the
// first look, and only the second would find it.
/// Checks nothing kept for the account at the address in hand contains `text`.
///
/// # Panics
///
/// Where an event or the password hash holds it, no address has been registered, there is no
/// account at it, its events cannot be read, or it has no password hash.
#[then(expr = "nothing kept for the account contains {string}")]
async fn nothing_kept_contains(world: &mut Accounts, text: String) {
    let account = world.confirmed_account_for(&world.address_in_hand()).await;
    for (_, data) in world.events_of(account.id()).await {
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
