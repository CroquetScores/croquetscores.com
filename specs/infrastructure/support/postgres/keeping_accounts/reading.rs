//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, that read accounts
//! back, and what is said of them.

use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{then, when};

use super::{KeepingAccounts, code_of};

/// Reads the account `id` back, and keeps it or the code of its refusal.
///
/// # Panics
///
/// As `KeepingAccounts::read_back` does: where nothing keeps accounts yet.
async fn reading(world: &mut KeepingAccounts, id: &AccountId) {
    match world.read_back(id).await {
        Ok(account) => world.read.push(account),
        Err(failure) => world.failure = Some(code_of(&failure)),
    }
}

/// Reads the account back, keeping it or the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, or nothing keeps accounts yet.
#[when(expr = "the account is read back")]
#[when(expr = "the account is read back with the new site's key")]
async fn the_account_is_read_back(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
}

/// Reads the account back twice, keeping each or the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, or nothing keeps accounts yet.
#[when(expr = "the account is read back twice")]
async fn read_back_twice(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
    reading(world, &id).await;
}

/// Reads the second account kept back, keeping it or the code of its refusal.
///
/// # Panics
///
/// Where fewer than two accounts were kept, or nothing keeps accounts yet.
#[when(expr = "the second account is read back")]
async fn the_second_account_is_read_back(world: &mut KeepingAccounts) {
    let second = world.kept_at(2);
    reading(world, &second).await;
}

impl KeepingAccounts {
    /// The account read back last.
    ///
    /// # Panics
    ///
    /// Where nothing was read back.
    pub fn last_read(&self) -> &Account {
        self.read
            .last()
            .unwrap_or_else(|| panic!("Nothing was read back: {:?}", self.failure))
    }
}

/// Checks the account read back last is called `name`.
///
/// # Panics
///
/// Where nothing was read back, or the account is called something else or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is called {string}")]
fn the_account_is_called(world: &mut KeepingAccounts, name: String) {
    assert_eq!(
        world.last_read().name().map(PersonName::as_str),
        Some(name.as_str())
    );
}

/// Checks the account read back last is reached at `address`.
///
/// # Panics
///
/// Where nothing was read back, or the account is reached at another address. Otherwise never in
/// practice: only where `Account::email_address` does, and it says why it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is reached at {string}")]
fn the_account_is_reached_at(world: &mut KeepingAccounts, address: String) {
    assert_eq!(world.last_read().email_address().as_str(), address);
}

/// Checks the account read back last is linked to the Google account `subject`.
///
/// # Panics
///
/// Where nothing was read back, or the account is linked to another Google account or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is linked to the Google account {string}")]
#[then(expr = "the Google account kept for the account is {string}")]
fn the_google_account(world: &mut KeepingAccounts, subject: String) {
    assert_eq!(world.last_read().google_subject(), Some(subject.as_str()));
}

/// Checks the account was read back twice, called the same both times.
///
/// # Panics
///
/// Where it was not read back twice, or the two are called differently.
#[then(expr = "it is called the same both times")]
fn called_the_same(world: &mut KeepingAccounts) {
    assert_eq!(world.read.len(), 2, "It was not read back twice.");
    assert_eq!(world.read[0].name(), world.read[1].name());
}

/// Checks the account was reached at the same address both times it was read back.
///
/// # Panics
///
/// Where it was read back fewer than twice, or the two are reached at different addresses.
/// Otherwise never in practice: only where `Account::email_address` does, and it says why it does
/// not.
#[then(expr = "it is reached at the same address both times")]
fn reached_the_same(world: &mut KeepingAccounts) {
    assert_eq!(world.read[0].email_address(), world.read[1].email_address());
}

/// Checks the last refusal was `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "reading it is refused with {string}")]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut KeepingAccounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "It was not refused with it."
    );
}

/// Checks nothing was refused.
///
/// # Panics
///
/// Where it was refused.
#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut KeepingAccounts) {
    assert_eq!(world.failure, None, "It was refused.");
}
