//! The steps of finding what every page needs to know of the account signed in to, over the world of
//! the application's features about accounts: askings sent through the mediator it is stood up in.
//! Included by the steps of finding a signed in account.
use croquetscores_application::operations::accounts::signing_in::signed_in_account::{
    AccountSignedInTo, SignedInAccount,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use cucumber::{then, when};

use crate::accounts::{Accounts, Lookup, code_of};

impl Accounts {
    /// Asks for what is known of the account written as `account`, and keeps what it was answered
    /// with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics, as
    /// `Mediator::query` says.
    async fn ask_for_the_signed_in_account(&mut self, account: String) {
        match self.mediator().query(SignedInAccount { account }).await {
            Ok(found) => {
                self.failure = None;
                self.signed_in_account = found.into();
            }
            Err(failure) => {
                self.signed_in_account = Lookup::NotLookedFor;
                self.failure = Some(code_of(&failure));
            }
        }
    }

    /// What the last asking was answered with.
    ///
    /// # Panics
    ///
    /// Where no signed in account has been asked for, the asking was refused, or there is none.
    fn the_signed_in_account(&self) -> &AccountSignedInTo {
        self.signed_in_account.expect_found(
            "No signed in account has been asked for.",
            "There is no signed in account.",
        )
    }
}

// Found by its address and not read back, so that a scenario can ask while the events refuse to be
// read.
/// Asks for the signed in account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, there is no account at it, no part of the application
/// has been stood up, or the mediator panics on the asking.
#[when(expr = "the signed in account for {string} is asked for")]
async fn the_signed_in_account_of(world: &mut Accounts, address: String) {
    let found = world
        .keeping()
        .find(&EmailAddress::new(&address).expect("an email address"))
        .await
        .unwrap_or_else(|| panic!("There is no account for {address}."));
    let account = found.value().to_owned();
    world.ask_for_the_signed_in_account(account).await;
}

/// Asks for the signed in account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the mediator panics on the asking.
#[when(expr = "the signed in account of that account is asked for")]
async fn the_signed_in_account_of_that_account(world: &mut Accounts) {
    let account = world.account_held();
    world.ask_for_the_signed_in_account(account).await;
}

/// Asks for the signed in account of an account never registered.
///
/// # Panics
///
/// Where the mediator panics on the asking.
#[when(expr = "the signed in account of an account nobody has is asked for")]
async fn the_signed_in_account_of_nobody(world: &mut Accounts) {
    world
        .ask_for_the_signed_in_account(AccountId::mint().value().to_owned())
        .await;
}

/// Asks for what is known of the account written as `account`.
///
/// # Panics
///
/// Where the mediator panics on the asking.
#[when(expr = "the signed in account written as {string} is asked for")]
async fn the_signed_in_account_written_as(world: &mut Accounts, account: String) {
    world.ask_for_the_signed_in_account(account).await;
}

/// Checks the signed in account has a password.
///
/// # Panics
///
/// Where it says it has none, or no signed in account has been asked for, the asking was refused,
/// or there is no signed in account.
#[then(expr = "the signed in account has a password")]
fn says_a_password(world: &mut Accounts) {
    assert!(
        world.the_signed_in_account().has_password,
        "It says it has none."
    );
}

/// Checks the signed in account has no password.
///
/// # Panics
///
/// Where it says it has one, or no signed in account has been asked for, the asking was refused, or
/// there is no signed in account.
#[then(expr = "the signed in account has no password")]
fn says_no_password(world: &mut Accounts) {
    assert!(
        !world.the_signed_in_account().has_password,
        "It says it has one."
    );
}

/// Checks the signed in account is an administrator.
///
/// # Panics
///
/// Where it says it is not, or no signed in account has been asked for, the asking was refused, or
/// there is no signed in account.
#[then(expr = "the signed in account is an administrator")]
fn says_an_administrator(world: &mut Accounts) {
    assert!(
        world.the_signed_in_account().is_administrator,
        "It says it is not."
    );
}

/// Checks the signed in account is not an administrator.
///
/// # Panics
///
/// Where it says it is, or no signed in account has been asked for, the asking was refused, or
/// there is no signed in account.
#[then(expr = "the signed in account is not an administrator")]
fn says_not_an_administrator(world: &mut Accounts) {
    assert!(
        !world.the_signed_in_account().is_administrator,
        "It says it is."
    );
}

/// Checks the last asking was answered with no signed in account.
///
/// # Panics
///
/// Where it was answered with one, was refused, or nothing has been asked yet.
#[then(expr = "there is no signed in account")]
fn there_is_no_signed_in_account(world: &mut Accounts) {
    assert_eq!(
        world.signed_in_account,
        Lookup::NothingFound,
        "It was answered {:?}, {:?}.",
        world.signed_in_account,
        world.failure
    );
}
