//! The steps of `forgotten_account.feature`, carried out against
//! `rust/crates/domain/src/accounts/forgotten_account.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::forgotten_account::{
    forgotten_api_key_label_of, forgotten_email_address_of, forgotten_google_subject_of,
    forgotten_name_of,
};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{World, given, then};

/// The account the scenario names.
#[derive(Debug, Default, World)]
struct Accounts {
    account: Option<AccountId>,
}

impl Accounts {
    /// The account the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account.
    fn account(&self) -> &AccountId {
        self.account.as_ref().expect("no account was named")
    }
}

/// Names the account written as `written`.
///
/// # Panics
///
/// Where `written` cannot be read as an account id.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Accounts, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

/// Checks that the name a forgotten account is given is `name`.
///
/// # Panics
///
/// Where the scenario named no account, or it is given another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a forgotten account is called {string}")]
fn a_forgotten_account_is_called(world: &mut Accounts, name: String) {
    assert_eq!(forgotten_name_of(world.account()), name);
}

/// Checks that the email address a forgotten account is given is `address`.
///
/// # Panics
///
/// Where the scenario named no account, or it is given another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a forgotten account is reached at {string}")]
fn a_forgotten_account_is_reached_at(world: &mut Accounts, address: String) {
    assert_eq!(forgotten_email_address_of(world.account()), address);
}

/// Checks that the Google account a forgotten account is linked to is `subject`.
///
/// # Panics
///
/// Where the scenario named no account, or it is linked to another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a forgotten account is linked to the Google account {string}")]
fn a_forgotten_account_is_linked_to(world: &mut Accounts, subject: String) {
    assert_eq!(forgotten_google_subject_of(world.account()), subject);
}

/// Checks that the label a forgotten account's key is given is `label`.
///
/// # Panics
///
/// Where the scenario named no account, or it is given another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a forgotten account's key is labelled {string}")]
fn a_forgotten_accounts_key_is_labelled(world: &mut Accounts, label: String) {
    assert_eq!(forgotten_api_key_label_of(world.account()), label);
}

/// Checks that the name a forgotten account is given would be accepted as a person's name.
///
/// # Panics
///
/// Where the scenario named no account, or the domain refuses it as a person's name.
#[then("the name a forgotten account is called is a name")]
fn the_name_is_a_name(world: &mut Accounts) {
    assert!(PersonName::new(&forgotten_name_of(world.account())).is_ok());
}

/// Checks that the email address a forgotten account is given would be accepted as one.
///
/// # Panics
///
/// Where the scenario named no account, or the domain refuses it as an email address.
#[then("the address a forgotten account is reached at is an address")]
fn the_address_is_an_address(world: &mut Accounts) {
    assert!(EmailAddress::new(&forgotten_email_address_of(world.account())).is_ok());
}

/// Checks that the label a forgotten account's key is given would be accepted as a key's label.
///
/// # Panics
///
/// Where the scenario named no account, or the domain refuses it as a key's label.
#[then("the label a forgotten account's key has is a label")]
fn the_label_is_a_label(world: &mut Accounts) {
    assert!(ApiKeyLabel::new(&forgotten_api_key_label_of(world.account())).is_ok());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Accounts::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/forgotten_account.feature"
    )));
}
