//! The steps of deleting a test tournament, over the world of the application's features about
//! accounts and tournaments: what the administrator says to its managers, deletings sent through
//! the mediator the application's tournaments are stood up in, about the tournament the scenario
//! looks at, and what the managers were emailed, read from what each email is filled with, since
//! how it is worded is the writer's, which is not yet ported. Included by the steps of deleting a
//! tournament.
use croquetscores_application::operations::tournaments::delete_tournament::DeleteTournament;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, SeenEmail};

/// What the administrator said, which a scenario that does not care what it was leaves as this.
const SAID_NOTHING_IN_PARTICULAR: &str = "The tournament has been deleted.";

/// A feature writes a line break as `\n`, since a step's text is one line.
fn with_its_lines(written: &str) -> String {
    written.replace("\\n", "\n")
}

impl Accounts {
    /// Sends a deleting of the tournament the scenario looks at, as the account registered at
    /// `address`, with the message the scenario said, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address or no account was registered at it, the scenario
    /// looks at no tournament, the application's tournaments are not stood up, or the mediator
    /// panics on the deleting.
    async fn delete_the_tournament(&mut self, address: &str) {
        let account = self.account_id_for(address);
        let message = self
            .tournaments
            .message
            .clone()
            .unwrap_or_else(|| SAID_NOTHING_IN_PARTICULAR.to_owned());
        let archive = self.tournaments.archiving_too;
        self.ask_about_the_tournament(account.value(), |account, tournament, at| {
            DeleteTournament::new(account, tournament, &message, archive, at)
        })
        .await;
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the message to the managers is {string}")]
fn the_message_is(world: &mut Accounts, message: String) {
    world.tournaments.message = Some(with_its_lines(&message));
}

#[given(expr = "archiving the tournament is asked for as well")]
fn archiving_too(world: &mut Accounts) {
    world.tournaments.archiving_too = true;
}

/// Deletes the tournament the scenario looks at, emailing its managers.
///
/// # Panics
///
/// As `Accounts::delete_the_tournament` does: where `address` is not an email address or no account
/// was registered at it, the scenario looks at no tournament, the application's tournaments are not
/// stood up, or the mediator panics on the deleting.
#[when(
    expr = "the reader signed in to the account for {string} emails the managers of the tournament that it is deleted"
)]
async fn emails_the_managers(world: &mut Accounts, address: String) {
    world.delete_the_tournament(&address).await;
}

/// Checks the one email queued for `address` is filled with `message`.
///
/// # Panics
///
/// Where other than one email is queued for `address`, or it is filled with another message.
#[then(expr = "the email queued for {string} is filled with the message {string}")]
async fn filled_with_the_message(world: &mut Accounts, address: String, message: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("message"), Some(&with_its_lines(&message)));
}

/// Checks the one email queued for `address` is sent for `website`.
///
/// # Panics
///
/// Where other than one email is queued for `address`, or it is sent for another website or none.
#[then(expr = "the email queued for {string} is sent for the website {string}")]
async fn sent_for_the_website(world: &mut Accounts, address: String, website: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.website, Some(website));
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent, as nothing
// being queued to be sent leaves it out.
/// Checks how many emails are waiting to be sent.
///
/// # Panics
///
/// Where another number are waiting, or nothing keeps accounts.
#[then(expr = "{int} email(s) is/are queued to be sent")]
async fn queued_to_be_sent(world: &mut Accounts, count: usize) {
    let waiting: Vec<SeenEmail> = world
        .emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    assert_eq!(waiting.len(), count, "Queued to be sent: {waiting:?}");
}
