//! The world of the application's features about accounts and tournaments, in
//! `support/accounts.rs`: what every
//! feature says.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::{given, then, when};

use super::{Accounts, SeenEmail, moment};

/// Sets the moment the scenario is at.
///
/// # Panics
///
/// Where the moment written cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Accounts, written: String) {
    world.now = Some(moment(&written));
}

/// Moves the scenario's moment on by `hours` hours. Here, with the world's moment, and not with
/// any one feature's steps, since features of several kinds wait on a clock.
///
/// # Panics
///
/// Where the time moved by is more milliseconds than an `i64` holds, or the moment moved to is
/// further from the start of 1970 than a moment can be, as `shifted_by` says: no number a feature
/// gives comes near either.
#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(croquetscores_application::moments::shifted_by(
        world.moment(),
        hours * croquetscores_application::moments::AN_HOUR,
    ));
}

/// Moves the account registered at `from` to `to`, confirming it first where it is not.
///
/// # Panics
///
/// Where no account was registered at `from`, either address is not an email address, no part of
/// the application has been stood up, the account cannot be read back, or confirming or moving it
/// is refused. Otherwise never in practice: only where `Account::change_email_address` or
/// `Account::confirm` does, and each says why it does not.
#[given(expr = "the account for {string} is moved to {string}")]
#[when(expr = "the account for {string} is moved to {string}")]
async fn the_account_for_is_moved(world: &mut Accounts, from: String, to: String) {
    world.the_account_for(&from).await;
    let hash = world.hash(&to);
    let address = EmailAddress::new(&to).expect("an email address");
    let name = PersonName::new("Sam Someone").expect("a name");
    // Only a confirmed account is moved, so one that is not is confirmed first.
    world
        .change(|account, at| {
            if !account.confirmed() {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed");
            }
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// A role as a feature names it, "Administrator" or "AC World Ranking Officer", written as a
/// request carries it. Not checked against the roles there are, since some scenarios name one there
/// is not, to see it refused.
pub fn role_written(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// A role, as a scenario names it, which has to be one there is.
///
/// # Panics
///
/// Where there is no role called `name`.
pub fn role_called(name: &str) -> Role {
    Role::from_str(&role_written(name))
        .unwrap_or_else(|_| panic!("There is no role called {name}."))
}

// Given and taken away by somebody the scenario does not name, since who may give one is for
// add_role.feature and remove_role.feature to say, and a scenario elsewhere only needs the role
// held.
/// Gives the account at `address` the role `role`.
///
/// # Panics
///
/// Where there is no role called `role`, no account at `address`, no part of the application has
/// been stood up, or giving the role is refused. Otherwise never in practice: only where
/// `Account::add_role` does, and it says why it does not.
#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Accounts, address: String, role: String) {
    let role = role_called(&role);
    let mut account = world.the_account_at(&address).await;
    account
        .add_role(role, &AccountId::mint(), world.moment())
        .expect("given");
    world.keep_aside(account).await;
}

/// Takes the role `role` away from the account at `address`.
///
/// # Panics
///
/// Where there is no role called `role`, no account at `address`, no part of the application has
/// been stood up, or taking the role away is refused. Otherwise never in practice: only where
/// `Account::remove_role` does, and it says why it does not.
#[given(expr = "{string} has had the role {string} taken away")]
async fn has_had_the_role_taken_away(world: &mut Accounts, address: String, role: String) {
    let role = role_called(&role);
    let mut account = world.the_account_at(&address).await;
    account
        .remove_role(role, &AccountId::mint(), world.moment())
        .expect("taken away");
    world.keep_aside(account).await;
}

/// Checks the last request was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "It was not refused with it."
    );
}

/// Checks the last request was not refused.
///
/// # Panics
///
/// Where it was refused.
#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
}

/// Checks an email of `kind` is queued for `to`.
///
/// # Panics
///
/// Where none is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "the email {string} is queued for {string}")]
async fn the_email_is_queued(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is not queued: {emails:?}"
    );
}

/// Checks no email of `kind` is queued for `to`.
///
/// # Panics
///
/// Where one is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "the email {string} is not queued for {string}")]
async fn is_not_queued_for(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        !emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is queued: {emails:?}"
    );
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent.
/// Checks no email is waiting to be sent.
///
/// # Panics
///
/// Where one is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "nothing is queued to be sent")]
async fn nothing_is_queued(world: &mut Accounts) {
    let waiting: Vec<SeenEmail> = world
        .emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    assert!(
        waiting.is_empty(),
        "Something is queued to be sent: {waiting:?}"
    );
}

/// Checks exactly one of the requests sent at once was refused, with `code`.
///
/// # Panics
///
/// Where none was, more than one was, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "one of them is refused with {string}")]
fn one_is_refused_with(world: &mut Accounts, code: String) {
    let refused: Vec<&String> = world.outcomes.iter().flatten().collect();
    assert_eq!(refused, [&code], "They were answered {:?}.", world.outcomes);
}
