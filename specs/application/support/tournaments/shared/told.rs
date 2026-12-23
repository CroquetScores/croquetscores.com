//! The steps the application's features about tournaments share, in `support/tournaments.rs`: what
//! the administrator was told.

use crate::accounts::Accounts;
use cucumber::then;

/// Checks the one email queued for `address` is written in English.
///
/// # Panics
///
/// Where it is written in another language, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} is written in English")]
async fn written_in_english(world: &mut Accounts, address: String) {
    assert_eq!(world.the_email_to(&address).await.language, "en");
}

/// Checks the one email queued for `address` names the tournament `name`.
///
/// # Panics
///
/// Where it names another, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} names the tournament {string}")]
async fn names_the_tournament(world: &mut Accounts, address: String, name: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("tournament"), Some(&name));
}

/// Checks the one email queued for `address` is about the tournament found at `found`.
///
/// # Panics
///
/// Where it is about another, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} is about the tournament at {string}")]
async fn about_the_tournament_at(world: &mut Accounts, address: String, found: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("address"), Some(&found));
}

/// Checks the one email queued for `address` says how the tournament was changed.
///
/// # Panics
///
/// Where it says another change, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} says the tournament was {word}")]
async fn says_the_tournament_was(world: &mut Accounts, address: String, change: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("change"), Some(&change));
}

/// Checks the one email queued for `address` says what level the tournament is.
///
/// # Panics
///
/// Where it says another level, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} says the tournament is {word}")]
async fn says_the_tournament_is(world: &mut Accounts, address: String, level: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("level"), Some(&level));
}
