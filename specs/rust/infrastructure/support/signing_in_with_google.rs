// The steps of signing in with Google, over the world of what keeps accounts and signing in's
// steps: its handler is put in the mediator signing in stands up, as the application has the two,
// over the same accounts, the accounts found by their address, and the accounts found by their
// Google account, which the scenario can have look too early or find an account about to be
// forgotten. Included by the steps of signing in and of signing in with Google.
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::accounts::sign_in_with_google::{
    AccountsByGoogleAccount, SignInWithGoogle, SignInWithGoogleHandler, SigningInWithGoogleWith,
};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount as ReadModel;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, GoogleFinding, Store};

// The accounts found by their Google account, doing what the scenario said the next finding does
// besides: in a task of its own, since what is done is kept in a request of its own, and the
// signing in it happens during is still underway on this one.
struct Watched {
    read_model: Arc<ReadModel>,
    next: Arc<Mutex<Option<GoogleFinding>>>,
}

#[async_trait]
impl AccountsByGoogleAccount for Watched {
    async fn find(&self, subject: &str) -> Result<Option<AccountId>, Failure> {
        let next = self.next.lock().expect("what the next does").take();
        match next {
            Some(GoogleFinding::TooEarly) => Ok(None),
            Some(GoogleFinding::ThenMeanwhile(done)) => {
                let found = self.read_model.find(subject).await?;
                crate::accounts::done_meanwhile(done).await?;
                Ok(found)
            }
            None => self.read_model.find(subject).await,
        }
    }
}

// Signing in with Google's handler, over what keeps the world's accounts.
pub fn handler(
    world: &Accounts,
) -> SignInWithGoogleHandler<
    Arc<croquetscores_application::projecting_event_store::ProjectingEventStore<Store>>,
> {
    SignInWithGoogleHandler::new(SigningInWithGoogleWith {
        accounts: Arc::new(AggregateRepository::new(
            Arc::clone(&world.keeping().projecting),
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        )),
        by_address: world.by_address(),
        by_google: Arc::new(Watched {
            read_model: Arc::clone(world.by_google.as_ref().expect("Nothing keeps accounts.")),
            next: Arc::clone(&world.google_finding),
        }),
        addresses: Arc::clone(world.hasher.as_ref().expect("a hasher"))
            as Arc<dyn EmailAddressHasher>,
    })
}

impl Accounts {
    pub fn sign_in_with_google(&self) -> SignInWithGoogle {
        SignInWithGoogle::new(
            &self.google.subject,
            &self.google.email_address,
            self.google.verified,
            self.google.name.as_deref(),
            Some(self.moment()),
        )
        .expect("a signing in with Google")
    }
}

// What is there already -----------------------------------------------------------------------

#[given(expr = "the account for {string} was linked to the Google account {string}")]
async fn was_linked(world: &mut Accounts, address: String, subject: String) {
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

#[given(expr = "the account for {string} is called {string}")]
async fn is_called(world: &mut Accounts, address: String, name: String) {
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    let name = PersonName::from(&name).expect("a name");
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

#[given(expr = "the next signing in with Google looks for its Google account before it is linked")]
fn looks_too_early(world: &mut Accounts) {
    *world.google_finding.lock().expect("what the next does") = Some(GoogleFinding::TooEarly);
}

#[given(expr = "the next signing in with Google finds its account before it is forgotten")]
async fn finds_before_forgotten(world: &mut Accounts) {
    let address = world
        .account
        .as_ref()
        .expect("No account has been linked.")
        .email_address()
        .as_str()
        .to_owned();
    let done = world
        .changed_later(&address, |account, at| account.forget(at))
        .await;
    *world.google_finding.lock().expect("what the next does") =
        Some(GoogleFinding::ThenMeanwhile(done));
}

// Signing in ----------------------------------------------------------------------------------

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

#[then(expr = "the account for {string} is linked to the Google account {string}")]
async fn is_linked_to(world: &mut Accounts, address: String, subject: String) {
    let account = world.the_account_at(&address).await;
    assert_eq!(account.google_subject(), Some(subject.as_str()));
}

#[then(expr = "the account for {string} is linked to no Google account")]
async fn is_linked_to_none(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    assert_eq!(account.google_subject(), None);
}

#[then(expr = "{string} has no account")]
async fn has_no_account(world: &mut Accounts, address: String) {
    world.ensure().await;
    assert!(
        world.account_at(&address).await.is_none(),
        "There is an account for {address}."
    );
}

// An account at the address that is none of those the scenario kept before.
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
