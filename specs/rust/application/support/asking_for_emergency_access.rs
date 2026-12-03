// The steps of asking for emergency access, and of asking when an account may ask again, over the
// world of the application's features about accounts: askings sent through the mediator they are
// stood up in, by people the scenario names and the accounts it made for them. Included by the
// steps of both.
use croquetscores_application::moments::{A_DAY, AN_HOUR, shifted_by};
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccess;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgain;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of, moment};

// The site's own website, which asking is made from unless a scenario says otherwise, and none does.
const THE_WEBSITE: &str = "croquetscores.com";

impl Accounts {
    fn address_of_person(&self, name: &str) -> String {
        self.people
            .iter()
            .find(|(called, _)| called == name)
            .map(|(_, address)| address.clone())
            .unwrap_or_else(|| panic!("There is no account called {name}."))
    }

    // Found by the address it was registered at rather than the address now held, so that an
    // account forgotten since, which nothing finds by its address any more, is still the one.
    fn id_of_person(&self, name: &str) -> AccountId {
        let address = self.address_of_person(name);
        self.registered_for(&address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."))
    }

    // Whatever came of it is kept for the scenario rather than thrown, since some of these
    // scenarios are about how it is refused.
    async fn ask_for_emergency_access(&mut self, by: Option<AccountId>) {
        let command = AskForEmergencyAccess::new(
            &self.emergency_message.clone(),
            THE_WEBSITE,
            Some(self.moment()),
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

    async fn the_email_for(&self, address: &str) -> crate::accounts::SeenEmail {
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

// Registered and confirmed at `begun`, with the name given: an account the site made itself, as
// opposed to one brought over from the old site.
async fn give_an_account(world: &mut Accounts, name: &str, address: &str, begun: i64) {
    world.people.push((name.to_owned(), address.to_owned()));
    let account = Account::register(
        AccountId::mint(),
        &EmailAddress::from(address).expect("an email address"),
        &world.hash(address),
        shifted_by(world.moment(), -begun),
    );
    world.keep(account, Some(address)).await;
    let called = PersonName::from(name).expect("a name");
    world
        .change(|account, at| {
            account
                .confirm(&called, Some("a password hash"), at)
                .expect("confirmed");
        })
        .await;
}

#[given(expr = "an account {string} at {string}")]
async fn an_account(world: &mut Accounts, name: String, address: String) {
    give_an_account(world, &name, &address, 0).await;
}

#[given(expr = "an account {string} at {string} begun {int} day(s) ago")]
async fn an_account_begun_days_ago(world: &mut Accounts, name: String, address: String, days: i64) {
    give_an_account(world, &name, &address, days * A_DAY).await;
}

#[given(expr = "an account {string} at {string} brought over from the old site")]
async fn an_account_from_the_old_site(world: &mut Accounts, name: String, address: String) {
    world.people.push((name.clone(), address.clone()));
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::from(&name).expect("a name"),
        &EmailAddress::from(&address).expect("an email address"),
        &world.hash(&address),
        // Nobody signs in as this account, so what it is kept with is only a placeholder.
        "a password hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

#[given(expr = "{string} is forgotten")]
#[when(expr = "{string} is forgotten")]
async fn is_forgotten(world: &mut Accounts, name: String) {
    let address = world.address_of_person(&name);
    let id = world.id_of_person(&name);
    let account = world.read_back(&id).await.expect("read back");
    world.account = Some(account);
    world.change(|account, at| account.forget(at)).await;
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
#[given(expr = "each character of the message takes more than one byte")]
fn each_character_is_wide(world: &mut Accounts) {
    world.emergency_message = "é".repeat(world.emergency_message.chars().count());
}

#[given(expr = "the message has spaces round it")]
fn the_message_has_spaces(world: &mut Accounts) {
    world.emergency_message = format!("  {}  ", world.emergency_message);
}

// Asking ---------------------------------------------------------------------------------------

#[given(expr = "{string} has asked for emergency access")]
async fn has_asked(world: &mut Accounts, name: String) {
    let who = world.id_of_person(&name);
    world.ask_for_emergency_access(Some(who)).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

#[when(expr = "{string} asks for emergency access")]
async fn asks(world: &mut Accounts, name: String) {
    let who = world.id_of_person(&name);
    world.ask_for_emergency_access(Some(who)).await;
}

#[when(expr = "somebody signed in as no one asks for emergency access")]
async fn nobody_asks(world: &mut Accounts) {
    world.ask_for_emergency_access(None).await;
}

#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR));
}

#[given(expr = "{int} hours and a minute have passed")]
fn hours_and_a_minute(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR + 60_000));
}

#[given(expr = "{int} hours and {int} minutes have passed")]
fn hours_and_minutes(world: &mut Accounts, hours: i64, minutes: i64) {
    world.now = Some(shifted_by(
        world.moment(),
        hours * AN_HOUR + minutes * 60_000,
    ));
}

#[when(expr = "{string} is asked when they may ask again")]
async fn asked_when(world: &mut Accounts, name: String) {
    let query = WhenEmergencyAccessMayBeAskedAgain {
        account: world.id_of_person(&name),
        at: world.moment(),
    };
    match world.mediator().query(query).await {
        Ok(until) => {
            world.failure = None;
            world.may_ask_again = Some(until);
        }
        Err(failure) => {
            world.may_ask_again = None;
            world.failure = Some(code_of(&failure));
        }
    }
}

#[then(expr = "they may ask now")]
fn they_may_ask_now(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.may_ask_again, Some(None));
}

#[then(expr = "they may ask again at {string}")]
fn they_may_ask_again_at(world: &mut Accounts, at: String) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.may_ask_again, Some(Some(moment(&at))));
}

// What was queued ------------------------------------------------------------------------------

#[then(expr = "{int} emails are queued")]
async fn emails_are_queued(world: &mut Accounts, count: usize) {
    assert_eq!(world.emails().await.len(), count);
}

#[then(expr = "the email queued for {string} is filled with the message {string}")]
async fn filled_with_the_message(world: &mut Accounts, address: String, message: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "message")
            .await,
        message
    );
}

#[then(expr = "the email queued for {string} names the sender {string}")]
async fn names_the_sender(world: &mut Accounts, address: String, name: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "senderName")
            .await,
        name
    );
}

#[then(expr = "the email queued for {string} gives the sender's address {string}")]
async fn gives_the_senders_address(world: &mut Accounts, address: String, sender: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "senderEmailAddress")
            .await,
        sender
    );
}

#[then(expr = "the email queued for {string} gives the moment {string}")]
async fn gives_the_moment(world: &mut Accounts, address: String, at: String) {
    assert_eq!(
        world.what_the_email_is_filled_with(&address, "when").await,
        moment(&at).to_iso_string()
    );
}

#[then(expr = "the email queued for {string} gives the age of the account as {string}")]
async fn gives_the_age(world: &mut Accounts, address: String, age: String) {
    assert_eq!(
        world
            .what_the_email_is_filled_with(&address, "accountAge")
            .await,
        age
    );
}

#[then(expr = "a reply to the email queued for {string} goes to {string}")]
async fn a_reply_goes_to(world: &mut Accounts, address: String, replies_to: String) {
    assert_eq!(
        world.the_email_for(&address).await.reply_to,
        Some(replies_to)
    );
}
