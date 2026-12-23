//! The steps of finding an account's profile, over the world of the application's features about
//! accounts: askings sent through the mediator finding profiles is stood up in. Included by the
//! steps of finding a profile.
use croquetscores_application::operations::accounts::profile::account_profile::{
    AccountProfile, Profile,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{Event, NameChanged};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Lookup, code_of};

impl Accounts {
    /// Asks for the profile of the account written as `account`, and keeps what it was answered
    /// with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics, as
    /// `Mediator::query` says.
    async fn ask_for_the_profile(&mut self, account: String) {
        match self.mediator().query(AccountProfile { account }).await {
            Ok(profile) => {
                self.failure = None;
                self.profile = profile.into();
            }
            Err(failure) => {
                self.profile = Lookup::NotLookedFor;
                self.failure = Some(code_of(&failure));
            }
        }
    }

    /// The profile the last asking was answered with.
    ///
    /// # Panics
    ///
    /// Where no profile has been asked for, the asking was refused, or there is no profile.
    fn the_profile(&self) -> &Profile {
        self.profile
            .expect_found("No profile has been asked for.", "There is no profile.")
    }
}

/// Asks for the profile of the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, or the mediator panics on the asking.
#[when(expr = "the profile of the account for {string} is asked for")]
async fn the_profile_of(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.ask_for_the_profile(account).await;
}

/// Asks for the profile of the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the mediator panics on the asking.
#[when(expr = "the profile of that account is asked for")]
async fn the_profile_of_that_account(world: &mut Accounts) {
    let account = world.account_held();
    world.ask_for_the_profile(account).await;
}

/// Asks for the profile of an account never registered.
///
/// # Panics
///
/// Where the mediator panics on the asking.
#[when(expr = "the profile of an account nobody has is asked for")]
async fn the_profile_of_nobody(world: &mut Accounts) {
    world
        .ask_for_the_profile(AccountId::mint().value().to_owned())
        .await;
}

/// Asks for the profile of the account written as `account`.
///
/// # Panics
///
/// Where the mediator panics on the asking.
#[when(expr = "the profile of the account written as {string} is asked for")]
async fn the_profile_written_as(world: &mut Accounts, account: String) {
    world.ask_for_the_profile(account).await;
}

// Written straight to its stream, as a kept event, an imported one or a later change to naming
// could leave it: naming an account refuses one never confirmed, so nothing else makes one.
/// Names the account at `address` `name` in its events, leaving it unconfirmed.
///
/// # Panics
///
/// Where there is no account at `address`, nothing keeps accounts, or the event is not kept.
#[given(expr = "the account for {string} is named {string} in its events, without being confirmed")]
async fn named_in_its_events(world: &mut Accounts, address: String, name: String) {
    let account = world.the_account_at(&address).await;
    let named = Event::NameChanged(NameChanged {
        created_by: account.id().to_string(),
        occurred_at: world.moment().to_iso_string(),
        name,
    });
    world
        .keeping()
        .append(account.id(), account.expected_version(), &[named])
        .await
        .expect("kept");
}

/// Checks the profile says the name `name`.
///
/// # Panics
///
/// Where it says another, or no profile has been asked for, the asking was refused, or there is no
/// profile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the profile says the name {string}")]
fn says_the_name(world: &mut Accounts, name: String) {
    assert_eq!(world.the_profile().name, name);
}

/// Checks the profile says the email address `address`.
///
/// # Panics
///
/// Where it says another, or no profile has been asked for, the asking was refused, or there is no
/// profile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the profile says the email address {string}")]
fn says_the_address(world: &mut Accounts, address: String) {
    assert_eq!(world.the_profile().email_address, address);
}

/// Checks the profile says the account has a password.
///
/// # Panics
///
/// Where it says it has none, or no profile has been asked for, the asking was refused, or there is
/// no profile.
#[then(expr = "the profile says the account has a password")]
fn says_a_password(world: &mut Accounts) {
    assert!(world.the_profile().has_password, "It says it has none.");
}

/// Checks the profile says the account has no password.
///
/// # Panics
///
/// Where it says it has one, or no profile has been asked for, the asking was refused, or there is
/// no profile.
#[then(expr = "the profile says the account has no password")]
fn says_no_password(world: &mut Accounts) {
    assert!(!world.the_profile().has_password, "It says it has one.");
}

/// Checks the profile says the account is an administrator.
///
/// # Panics
///
/// Where it says it is not, or no profile has been asked for, the asking was refused, or there is
/// no profile.
#[then(expr = "the profile says the account is an administrator")]
fn says_an_administrator(world: &mut Accounts) {
    assert!(world.the_profile().is_administrator, "It says it is not.");
}

/// Checks the profile says the account is not an administrator.
///
/// # Panics
///
/// Where it says it is, or no profile has been asked for, the asking was refused, or there is no
/// profile.
#[then(expr = "the profile says the account is not an administrator")]
fn says_not_an_administrator(world: &mut Accounts) {
    assert!(!world.the_profile().is_administrator, "It says it is.");
}

/// Checks the last asking was answered with no profile.
///
/// # Panics
///
/// Where it was answered with one, was refused, or nothing has been asked yet.
#[then(expr = "there is no profile")]
fn there_is_no_profile(world: &mut Accounts) {
    assert_eq!(
        world.profile,
        Lookup::NothingFound,
        "It was answered {:?}, {:?}.",
        world.profile,
        world.failure
    );
}
