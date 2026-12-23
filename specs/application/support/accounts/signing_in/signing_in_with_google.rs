//! The steps of signing in with Google, over the world of the application's features about accounts
//! and signing in's steps: its handler is put in the mediator signing in is stood up in, as the
//! application has the two, over accounts found by their Google account, which the scenario can
//! have look too early or find an account about to be forgotten. Included by the steps of signing
//! in and of signing in with Google.
use croquetscores_application::operations::accounts::signing_in::sign_in_with_google::SignInWithGoogle;
use croquetscores_domain::accounts::account::Account;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, GoogleFinding};

impl Accounts {
    /// A signing in with what the scenario says Google gives, at the scenario's moment.
    pub fn sign_in_with_google(&self) -> SignInWithGoogle {
        SignInWithGoogle::new(
            &self.google.subject,
            &self.google.email_address,
            self.google.verified,
            self.google.name.as_deref(),
            self.moment(),
        )
    }
}

// What is there already -----------------------------------------------------------------------

/// Links the account at `address` to the Google account `subject`.
///
/// # Panics
///
/// Where linking is refused, or no account is found at `address`, or nothing keeps accounts.
/// Otherwise never in practice: only where `Account::link_google_account` does, and it says why it
/// does not.
#[given(expr = "the account for {string} was linked to the Google account {string}")]
async fn was_linked(world: &mut Accounts, address: String, subject: String) {
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

/// Calls the account at `address` `name`.
///
/// # Panics
///
/// Where `name` is not a person's name, or the account refuses it; or where no account is found at
/// `address`, or nothing keeps accounts. Otherwise never in practice: only where
/// `Account::change_name` does, and it says why it does not.
#[given(expr = "the account for {string} is called {string}")]
async fn is_called(world: &mut Accounts, address: String, name: String) {
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    let name = PersonName::new(&name).expect("a name");
    world
        .change(|account, at| account.change_name(&name, at).expect("named"))
        .await;
}

// What Google says ----------------------------------------------------------------------------

#[given(expr = "Google knows the reader as {string}")]
fn google_knows(world: &mut Accounts, subject: String) {
    world.google.subject = subject;
}

#[given(expr = "Google gives the email address {string}")]
fn google_gives_the_address(world: &mut Accounts, address: String) {
    world.google.email_address = address;
}

#[given(expr = "Google has verified the email address")]
fn google_has_verified(world: &mut Accounts) {
    world.google.verified = true;
}

#[given(expr = "Google has not verified the email address")]
fn google_has_not_verified(world: &mut Accounts) {
    world.google.verified = false;
}

#[given(expr = "Google calls the reader {string}")]
fn google_calls(world: &mut Accounts, name: String) {
    world.google.name = Some(name);
}

#[given(expr = "Google gives no name")]
fn google_gives_no_name(world: &mut Accounts) {
    world.google.name = None;
}

// What the next finding does besides. The account it finds is the one the scenario last did
// something to, which is the one it linked. -----------------------------------------------------

/// Has the next signing in with Google look for its Google account too early.
///
/// # Panics
///
/// Where the lock on what the next finding does is poisoned.
#[given(expr = "the next signing in with Google looks for its Google account before it is linked")]
fn looks_too_early(world: &mut Accounts) {
    *world.google_finding.lock().expect("what the next does") = Some(GoogleFinding::TooEarly);
}

/// Has the account the scenario last did something to forgotten just after the next signing in
/// with Google finds it.
///
/// # Panics
///
/// Where the scenario has done nothing to an account yet, or the lock on what the next finding does
/// is poisoned; or where the account cannot be read back, as `changed_later` says. What is kept
/// later panics where keeping it fails. Otherwise never in practice: only where
/// `Account::email_address` or `Account::forget` does, and each says why it does not.
#[given(expr = "the next signing in with Google finds its account before it is forgotten")]
async fn finds_before_forgotten(world: &mut Accounts) {
    let address = world
        .account
        .as_ref()
        .expect("No account has been linked.")
        .email_address()
        .as_str()
        .to_owned();
    let done = world.changed_later(&address, Account::forget).await;
    *world.google_finding.lock().expect("what the next does") =
        Some(GoogleFinding::ThenMeanwhile(done));
}

// Signing in ----------------------------------------------------------------------------------

/// Sends a signing in with Google.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
#[given(expr = "signing in with Google has been sent")]
#[when(expr = "signing in with Google is sent")]
async fn signing_in_with_google_is_sent(world: &mut Accounts) {
    let command = world.sign_in_with_google();
    let outcome = world.mediator().send(command).await;
    world.signed_in(outcome);
}

#[given(expr = "{int} signings in with Google")]
fn signings_in_with_google(world: &mut Accounts, many: usize) {
    world.google_waiting += many;
}

// What came of it -----------------------------------------------------------------------------

/// Checks the account at `address` is linked to the Google account `subject`.
///
/// # Panics
///
/// Where it is linked to another, or to none; or where no account is found at `address`, or nothing
/// keeps accounts.
#[then(expr = "the account for {string} is linked to the Google account {string}")]
async fn is_linked_to(world: &mut Accounts, address: String, subject: String) {
    let account = world.the_account_at(&address).await;
    assert_eq!(account.google_subject(), Some(subject.as_str()));
}

/// Checks the account at `address` is linked to no Google account.
///
/// # Panics
///
/// Where it is linked to one; or where no account is found at `address`, or nothing keeps accounts.
#[then(expr = "the account for {string} is linked to no Google account")]
async fn is_linked_to_none(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    assert_eq!(account.google_subject(), None);
}

/// Checks no account is found at `address`.
///
/// # Panics
///
/// Where one is, or `address` is not an email address; or where nothing keeps accounts, or looking
/// for the account or reading it back fails.
#[then(expr = "{string} has no account")]
async fn has_no_account(world: &mut Accounts, address: String) {
    assert!(
        world.account_at(&address).await.is_none(),
        "There is an account for {address}."
    );
}

/// An account at the address that is none of those the scenario kept before.
///
/// # Panics
///
/// Where the last signing in was answered with another account, one kept before, or refused; or
/// where no account is found at `address`, or nothing keeps accounts.
#[then(expr = "it is answered with a new account for {string}")]
async fn answered_with_a_new_account(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    assert_eq!(
        world.answers.last(),
        Some(&Some(id.clone())),
        "{:?}",
        world.failure
    );
    assert!(
        !world.kept.contains(&id),
        "It was answered with an account that was there before."
    );
}
