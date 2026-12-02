// The steps of finding an account's profile, over the world of the application's features about
// accounts: askings sent through the mediator finding profiles is stood up in. Included by the
// steps of finding a profile.
use croquetscores_application::operations::accounts::account_profile::{AccountProfile, Profile};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{Event, NameChanged};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    async fn ask_for_the_profile(&mut self, account: String) {
        match self.mediator().query(AccountProfile { account }).await {
            Ok(profile) => {
                self.failure = None;
                self.profile = Some(profile);
            }
            Err(failure) => {
                self.profile = None;
                self.failure = Some(code_of(&failure));
            }
        }
    }

    fn the_profile(&self) -> &Profile {
        self.profile
            .as_ref()
            .expect("No profile has been asked for.")
            .as_ref()
            .expect("There is no profile.")
    }
}

#[when(expr = "the profile of the account for {string} is asked for")]
async fn the_profile_of(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.ask_for_the_profile(account).await;
}

#[when(expr = "the profile of that account is asked for")]
async fn the_profile_of_that_account(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.ask_for_the_profile(account).await;
}

#[when(expr = "the profile of an account nobody has is asked for")]
async fn the_profile_of_nobody(world: &mut Accounts) {
    world
        .ask_for_the_profile(AccountId::mint().value().to_owned())
        .await;
}

#[when(expr = "the profile of the account written as {string} is asked for")]
async fn the_profile_written_as(world: &mut Accounts, account: String) {
    world.ask_for_the_profile(account).await;
}

// Written straight to its stream, as a kept event, an imported one or a later change to naming
// could leave it: naming an account refuses one never confirmed, so nothing else makes one.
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

#[then(expr = "the profile says the name {string}")]
fn says_the_name(world: &mut Accounts, name: String) {
    assert_eq!(world.the_profile().name, name);
}

#[then(expr = "the profile says the email address {string}")]
fn says_the_address(world: &mut Accounts, address: String) {
    assert_eq!(world.the_profile().email_address, address);
}

#[then(expr = "the profile says the account has a password")]
fn says_a_password(world: &mut Accounts) {
    assert!(world.the_profile().has_password, "It says it has none.");
}

#[then(expr = "the profile says the account has no password")]
fn says_no_password(world: &mut Accounts) {
    assert!(!world.the_profile().has_password, "It says it has one.");
}

#[then(expr = "the profile says the account is an administrator")]
fn says_an_administrator(world: &mut Accounts) {
    assert!(world.the_profile().is_administrator, "It says it is not.");
}

#[then(expr = "the profile says the account is not an administrator")]
fn says_not_an_administrator(world: &mut Accounts) {
    assert!(!world.the_profile().is_administrator, "It says it is.");
}

#[then(expr = "there is no profile")]
fn there_is_no_profile(world: &mut Accounts) {
    assert_eq!(
        world.profile,
        Some(None),
        "It was answered {:?}, {:?}.",
        world.profile,
        world.failure
    );
}
