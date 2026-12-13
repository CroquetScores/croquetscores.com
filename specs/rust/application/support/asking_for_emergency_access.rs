//! The steps of asking for emergency access, and of asking when an account may ask again, over the
//! world of the application's features about accounts: askings sent through the mediator they are
//! stood up in, by people the scenario names and the accounts it made for them. Included by the
//! steps of both.
use croquetscores_application::moments::{A_DAY, AN_HOUR, shifted_by};
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccess;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgain;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Lookup, SeenEmail, code_of, moment};

/// The site's own website, which asking is made from unless a scenario says otherwise, and none
/// does.
const THE_WEBSITE: &str = "croquetscores.com";

impl Accounts {
    /// The email address of the account the scenario gave `name`.
    ///
    /// # Panics
    ///
    /// Where the scenario gave nobody an account called `name`.
    fn address_of_person(&self, name: &str) -> String {
        self.people
            .iter()
            .find(|(called, _)| called == name)
            .unwrap_or_else(|| panic!("There is no account called {name}."))
            .1
            .clone()
    }

    // Found by the address it was registered at rather than the address now held, so that an
    // account forgotten since, which nothing finds by its address any more, is still the one.
    /// The id of the account the scenario gave `name`.
    ///
    /// # Panics
    ///
    /// Where the scenario gave nobody an account called `name`, or no account was registered at its
    /// email address.
    fn id_of_person(&self, name: &str) -> AccountId {
        let address = self.address_of_person(name);
        self.registered_for(&address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."))
    }

    // Whatever came of it is kept for the scenario rather than thrown, since some of these
    // scenarios are about how it is refused.
    /// Sends an asking for emergency access, as the account `by` where there is one, and keeps what
    /// came of it.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::send` says.
    async fn ask_for_emergency_access(&mut self, by: Option<AccountId>) {
        let command = AskForEmergencyAccess::new(
            self.emergency_message.clone(),
            THE_WEBSITE,
            self.moment(),
            by,
        );
        match command {
            Ok(command) => {
                let outcome = self.mediator().send(command).await;
                self.settle(outcome);
            }
            Err(refused) => self.failure = Some(refused.code().to_owned()),
        }
    }

    /// The one email queued for `address`.
    ///
    /// # Panics
    ///
    /// Where not exactly one email is queued for `address`, no part of the application keeps
    /// accounts, or reading the queue fails.
    async fn the_email_for(&self, address: &str) -> SeenEmail {
        let queued: Vec<_> = self
            .emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect();
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("one email")
    }

    /// What the one email queued for `address` is filled with as `key`.
    ///
    /// # Panics
    ///
    /// Where not exactly one email is queued for `address`, no part of the application keeps
    /// accounts, reading the queue fails, or it is filled with no `key`.
    async fn what_the_email_is_filled_with(&self, address: &str, key: &str) -> String {
        self.the_email_for(address)
            .await
            .fill
            .get(key)
            .cloned()
            .unwrap_or_else(|| panic!("It is filled with no {key}."))
    }
}

// Who has an account -------------------------------------------------------------------------

/// Registered and confirmed at `begun`, with the name given: an account the site made itself, as
/// opposed to one brought over from the old site.
///
/// # Panics
///
/// Where `address` is not an email address, `name` is not a name, no part of the application keeps
/// accounts, reading the account back fails, or confirming it is refused. Otherwise never in
/// practice: only where `Account::confirm` or `Account::register` does, and each says why it does
/// not.
async fn give_an_account(world: &mut Accounts, name: &str, address: &str, begun: i64) {
    world.people.push((name.to_owned(), address.to_owned()));
    let account = Account::register(
        AccountId::mint(),
        &EmailAddress::new(address).expect("an email address"),
        &world.hash(address),
        shifted_by(world.moment(), -begun),
    );
    world.keep(account, Some(address)).await;
    let called = PersonName::new(name).expect("a name");
    world
        .change(|account, at| {
            account
                .confirm(&called, Some("a password hash"), at)
                .expect("confirmed");
        })
        .await;
}

/// Gives `name` an account at `address`, begun now.
///
/// # Panics
///
/// Where `address` is not an email address, `name` is not a name, no part of the application keeps
/// accounts, reading the account back fails, or confirming it is refused. Where `give_an_account`
/// does, as it says.
#[given(expr = "an account {string} at {string}")]
async fn an_account(world: &mut Accounts, name: String, address: String) {
    give_an_account(world, &name, &address, 0).await;
}

/// Gives `name` an account at `address`, begun `days` days ago.
///
/// # Panics
///
/// Where `address` is not an email address, `name` is not a name, no part of the application keeps
/// accounts, reading the account back fails, confirming it is refused, the time moved by is more
/// milliseconds than an `i64` holds, or the moment moved to is further from the start of 1970 than
/// a moment can be, as `shifted_by` says: no number a feature gives comes near either. Where
/// `give_an_account` does, as it says.
#[given(expr = "an account {string} at {string} begun {int} day(s) ago")]
async fn an_account_begun_days_ago(world: &mut Accounts, name: String, address: String, days: i64) {
    give_an_account(world, &name, &address, days * A_DAY).await;
}

/// Gives `name` an account at `address`, brought over from the old site.
///
/// # Panics
///
/// Where `name` is not a name, `address` is not an email address, or no part of the application
/// keeps accounts. Otherwise never in practice: only where `Account::bring_over` does, and it says
/// why it does not.
#[given(expr = "an account {string} at {string} brought over from the old site")]
async fn an_account_from_the_old_site(world: &mut Accounts, name: String, address: String) {
    world.people.push((name.clone(), address.clone()));
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::new(&name).expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        // Nobody signs in as this account, so what it is kept with is only a placeholder.
        "a password hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

/// Forgets the account of `name`, and checks it is no longer found at its email address.
///
/// # Panics
///
/// Where the scenario gave nobody an account called `name`, no account was registered at its email
/// address, no part of the application keeps accounts, reading it back or looking for it fails, or
/// it is still found there. Otherwise never in practice: only where `Account::forget` does, and it
/// says why it does not.
#[given(expr = "{string} is forgotten")]
#[when(expr = "{string} is forgotten")]
async fn is_forgotten(world: &mut Accounts, name: String) {
    let address = world.address_of_person(&name);
    let id = world.id_of_person(&name);
    let account = world.read_back(&id).await.expect("read back");
    world.account = Some(account);
    world.change(Account::forget).await;
    assert!(
        world.account_at(&address).await.is_none(),
        "It is still found at {address}."
    );
}

// What is said ---------------------------------------------------------------------------------

#[given(expr = "the message {string}")]
fn the_message(world: &mut Accounts, message: String) {
    world.emergency_message = message;
}

#[given(expr = "a message of {int} characters")]
fn a_message_of(world: &mut Accounts, characters: usize) {
    world.emergency_message = "x".repeat(characters);
}

// "é" takes two bytes where "x" takes one, so a count of bytes would find 4000.
/// Makes each character of the message one that takes two bytes.
#[given(expr = "each character of the message takes more than one byte")]
fn each_character_is_wide(world: &mut Accounts) {
    world.emergency_message = "é".repeat(world.emergency_message.chars().count());
}

#[given(expr = "the message has spaces round it")]
fn the_message_has_spaces(world: &mut Accounts) {
    world.emergency_message = format!("  {}  ", world.emergency_message);
}

// Asking ---------------------------------------------------------------------------------------

/// Asks for emergency access as the account of `name`.
///
/// # Panics
///
/// Where the scenario gave nobody an account called `name`, no account was registered at its email
/// address, the asking could not be sent, as `Accounts::ask_for_emergency_access` says, or it was
/// refused.
#[given(expr = "{string} has asked for emergency access")]
async fn has_asked(world: &mut Accounts, name: String) {
    let who = world.id_of_person(&name);
    world.ask_for_emergency_access(Some(who)).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

/// Asks for emergency access as the account of `name`.
///
/// # Panics
///
/// Where the scenario gave nobody an account called `name`, no account was registered at its email
/// address, or the asking could not be sent, as `Accounts::ask_for_emergency_access` says.
#[when(expr = "{string} asks for emergency access")]
async fn asks(world: &mut Accounts, name: String) {
    let who = world.id_of_person(&name);
    world.ask_for_emergency_access(Some(who)).await;
}

/// Asks for emergency access signed in as no one.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_emergency_access` says.
#[when(expr = "somebody signed in as no one asks for emergency access")]
async fn nobody_asks(world: &mut Accounts) {
    world.ask_for_emergency_access(None).await;
}

/// Moves the scenario's moment on by `hours` hours.
///
/// # Panics
///
/// Where the time moved by is more milliseconds than an `i64` holds, or the moment moved to is
/// further from the start of 1970 than a moment can be, as `shifted_by` says: no number a feature
/// gives comes near either.
#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR));
}

/// Moves the scenario's moment on by `hours` hours and a minute.
///
/// # Panics
///
/// Where the time moved by is more milliseconds than an `i64` holds, or the moment moved to is
/// further from the start of 1970 than a moment can be, as `shifted_by` says: no number a feature
/// gives comes near either.
#[given(expr = "{int} hours and a minute have passed")]
fn hours_and_a_minute(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR + 60_000));
}

/// Moves the scenario's moment on by `hours` hours and `minutes` minutes.
///
/// # Panics
///
/// Where the time moved by is more milliseconds than an `i64` holds, or the moment moved to is
/// further from the start of 1970 than a moment can be, as `shifted_by` says: no number a feature
/// gives comes near either.
#[given(expr = "{int} hours and {int} minutes have passed")]
fn hours_and_minutes(world: &mut Accounts, hours: i64, minutes: i64) {
    world.now = Some(shifted_by(
        world.moment(),
        hours * AN_HOUR + minutes * 60_000,
    ));
}

/// Asks when the account of `name` may ask for emergency access again, and keeps what came of it.
///
/// # Panics
///
/// Where the scenario gave nobody an account called `name`, no account was registered at its email
/// address, or no part of the application has been stood up or the asking panics in the mediator,
/// as `Mediator::query` says.
#[when(expr = "{string} is asked when they may ask again")]
async fn asked_when(world: &mut Accounts, name: String) {
    let query = WhenEmergencyAccessMayBeAskedAgain {
        account: world.id_of_person(&name),
        at: world.moment(),
    };
    match world.mediator().query(query).await {
        Ok(until) => {
            world.failure = None;
            world.may_ask_again = until.into();
        }
        Err(failure) => {
            world.may_ask_again = Lookup::NotLookedFor;
            world.failure = Some(code_of(&failure));
        }
    }
}

/// Checks the account asked about may ask now.
///
/// # Panics
///
/// Where the asking was refused, nothing was asked yet, or the account may ask only later.
#[then(expr = "they may ask now")]
fn they_may_ask_now(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.may_ask_again, Lookup::NothingFound);
}

/// Checks the account asked about may ask again at `at`.
///
/// # Panics
///
/// Where the asking was refused, nothing was asked yet, the account may ask at another moment or
/// now, or `at` is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "they may ask again at {string}")]
fn they_may_ask_again_at(world: &mut Accounts, at: String) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.may_ask_again, Lookup::Found(moment(&at)));
}

// What was queued ------------------------------------------------------------------------------

/// Checks how many emails are queued.
///
/// # Panics
///
/// Where another number are queued, no part of the application keeps accounts, or reading the queue
/// fails.
#[then(expr = "{int} emails are queued")]
async fn emails_are_queued(world: &mut Accounts, count: usize) {
    assert_eq!(world.emails().await.len(), count);
}

/// Checks the email queued for `address` is filled with the message `message`.
///
/// # Panics
///
/// Where it is filled with something else or with no message, not exactly one email is queued for
/// `address`, no part of the application keeps accounts, or reading the queue fails.
#[then(expr = "the email queued for {string} is filled with the message {string}")]
async fn filled_with_the_message(world: &mut Accounts, address: String, message: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "message")
            .await,
        message
    );
}

/// Checks the email queued for `address` names the sender `name`.
///
/// # Panics
///
/// Where it is filled with something else or with no sender's name, not exactly one email is queued
/// for `address`, no part of the application keeps accounts, or reading the queue fails.
#[then(expr = "the email queued for {string} names the sender {string}")]
async fn names_the_sender(world: &mut Accounts, address: String, name: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "senderName")
            .await,
        name
    );
}

/// Checks the email queued for `address` gives the sender's email address as `sender`.
///
/// # Panics
///
/// Where it is filled with something else or with no sender's email address, not exactly one email
/// is queued for `address`, no part of the application keeps accounts, or reading the queue fails.
#[then(expr = "the email queued for {string} gives the sender's address {string}")]
async fn gives_the_senders_address(world: &mut Accounts, address: String, sender: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "senderEmailAddress")
            .await,
        sender
    );
}

/// Checks the email queued for `address` gives the moment `at`.
///
/// # Panics
///
/// Where `at` is not a moment, it is filled with something else or with no moment, not exactly one
/// email is queued for `address`, no part of the application keeps accounts, or reading the queue
/// fails.
#[then(expr = "the email queued for {string} gives the moment {string}")]
async fn gives_the_moment(world: &mut Accounts, address: String, at: String) {
    assert_eq!(
        world.what_the_email_is_filled_with(&address, "when").await,
        moment(&at).to_iso_string()
    );
}

/// Checks the email queued for `address` gives the age of the account as `age`.
///
/// # Panics
///
/// Where it is filled with something else or with no age, not exactly one email is queued for
/// `address`, no part of the application keeps accounts, or reading the queue fails.
#[then(expr = "the email queued for {string} gives the age of the account as {string}")]
async fn gives_the_age(world: &mut Accounts, address: String, age: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "accountAge")
            .await,
        age
    );
}

/// Checks a reply to the email queued for `address` goes to `replies_to`.
///
/// # Panics
///
/// Where it goes elsewhere or nowhere, not exactly one email is queued for `address`, no part of
/// the application keeps accounts, or reading the queue fails.
#[then(expr = "a reply to the email queued for {string} goes to {string}")]
async fn a_reply_goes_to(world: &mut Accounts, address: String, replies_to: String) {
    assert_eq!(
        world.the_email_for(&address).await.reply_to,
        Some(replies_to)
    );
}
