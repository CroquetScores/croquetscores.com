// The steps of signing in with an email address and a password, over the world of what keeps
// accounts: the application's mediator, running each signing in in a transaction, with signing
// in's handler over the accounts, the accounts found by their address, and the application's
// password hasher, which checks today's hashes and the old site's. Accounts are kept straight to
// the store, as they would be by registering and confirming, with their passwords hashed by the
// same hasher. Included by the steps of signing in.
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::sign_in::{SignIn, SignInHandler};
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::imported_password_hasher::{IMPORTED, ImportedPasswordHasher};
use croquetscores_infrastructure::old_site_password_hasher::OldSitePasswordHasher;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, WhileChecking, code_of};

// The application's hasher, which does what the scenario said is to be done while a password is
// checked before it checks it: in a task of its own, since what is done is kept in a request of its
// own, and the signing in it happens during is still underway on this one.
struct Interrupting {
    hasher: Arc<ImportedPasswordHasher>,
    while_checking: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl PasswordHasher for Interrupting {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.hasher.hash(password).await
    }

    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        let done = self.while_checking.lock().expect("what is done").take();
        if let Some(done) = done {
            crate::accounts::done_meanwhile(done).await?;
        }
        self.hasher.check(password, hash).await
    }
}
use crate::old_site::{SCENARIOS_SITE_SALT, old_hash_of};

impl Accounts {
    fn hasher_for_signing_in(&self) -> Arc<ImportedPasswordHasher> {
        Arc::clone(
            &self
                .signing_in
                .as_ref()
                .expect("The application's signing in has not been stood up.")
                .0
                .hasher,
        )
    }

    fn while_checking(&self) -> Arc<Mutex<Option<WhileChecking>>> {
        Arc::clone(
            &self
                .signing_in
                .as_ref()
                .expect("The application's signing in has not been stood up.")
                .0
                .while_checking,
        )
    }

    // `change` made to the account at `address` while the next password is checked, and kept in a
    // request of its own, as a request that reached it in the meantime would keep it.
    async fn changed_while_checking(
        &mut self,
        address: &str,
        change: impl FnOnce(&mut Account, croquetscores_domain::read_only_date::ReadOnlyDate),
    ) {
        let done = self.changed_later(address, change).await;
        *self.while_checking().lock().expect("what is done") = Some(done);
    }

    // `change` made to the account at `address`, to be kept later in a request of its own, as a
    // request that reached it in the meantime would keep it.
    pub async fn changed_later(
        &mut self,
        address: &str,
        change: impl FnOnce(&mut Account, croquetscores_domain::read_only_date::ReadOnlyDate),
    ) -> WhileChecking {
        let mut account = self.the_account_at(address).await;
        change(&mut account, self.moment());
        let id = account.id().clone();
        let expected = account.expected_version();
        let events = account.recorded().to_vec();
        let unit_of_work = self.unit_of_work();
        let projecting = Arc::clone(&self.keeping().projecting);
        Box::pin(async move {
            unit_of_work
                .in_transaction(|| async {
                    projecting
                        .append_events(id.value(), expected, &events)
                        .await
                })
                .await
                .expect("kept");
        })
    }

    fn argon2(&self) -> Arc<Argon2id> {
        Arc::clone(
            &self
                .signing_in
                .as_ref()
                .expect("The application's signing in has not been stood up.")
                .0
                .argon2,
        )
    }

    fn sign_in(&self, address: &str, password: &str) -> SignIn {
        SignIn::new(address, password, Some(self.moment())).expect("a signing in")
    }

    // Kept for the scenario to look at: the account answered with, or the code it was refused with.
    pub fn signed_in(&mut self, outcome: Result<AccountId, Failure>) {
        match outcome {
            Ok(id) => {
                self.failure = None;
                self.answers.push(Some(id));
            }
            Err(failure) => {
                self.failure = Some(code_of(&failure));
                self.answers.push(None);
            }
        }
    }

    pub async fn the_account_at(&self, address: &str) -> Account {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
    }
}

// The application's password hasher, which checks today's hashes and the old site's, made the first
// time anything stood up asks for it, so that everything stood up beside it checks and hashes alike.
pub async fn the_application_hasher(world: &mut Accounts) -> Arc<ImportedPasswordHasher> {
    if world.signing_in.is_none() {
        let argon2 = Arc::new(Argon2id::default());
        let old_site =
            Arc::new(OldSitePasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt"));
        let hasher = Arc::new(ImportedPasswordHasher::new(
            Arc::clone(&argon2),
            Some(old_site),
        ));
        hasher.prepare().await.expect("prepared");
        world.signing_in = Some(crate::accounts::Opaque(crate::accounts::SigningIn {
            argon2,
            hasher,
            while_checking: Arc::default(),
        }));
    }
    Arc::clone(&world.signing_in.as_ref().expect("a hasher").0.hasher)
}

#[given(expr = "the application's signing in")]
#[given(expr = "the application's signing in with Google")]
async fn the_applications_signing_in(world: &mut Accounts) {
    world.ensure().await;
    let unit_of_work = world.unit_of_work();
    let hasher = the_application_hasher(world).await;
    let accounts = Arc::new(AggregateRepository::new(
        Arc::clone(&world.keeping().projecting),
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ));
    let while_checking = Arc::clone(
        &world
            .signing_in
            .as_ref()
            .expect("a hasher")
            .0
            .while_checking,
    );
    let handler = SignInHandler::new(
        accounts,
        world.by_address(),
        Arc::new(Interrupting {
            hasher: Arc::clone(&hasher),
            while_checking: Arc::clone(&while_checking),
        }),
    );
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(TransactionBehaviour::new(unit_of_work));
    mediator.handle_command(handler).expect("registered");
    // Signing in with Google beside it, as the application has the two.
    mediator
        .handle_command(crate::signing_in_with_google::handler(world))
        .expect("registered");
    world.mediator = Some(mediator);
}

// What is there already -----------------------------------------------------------------------

#[given(expr = "the password of the account for {string} is {string}")]
async fn the_password_is(world: &mut Accounts, address: String, password: String) {
    let hash = world
        .hasher_for_signing_in()
        .hash(&password)
        .await
        .expect("hashed");
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    world
        .change(|account, at| account.set_new_password(&hash, at).expect("set"))
        .await;
}

// As signing in with Google leaves one: confirmed, and given no password.
#[given(expr = "{string} has an account, confirmed with Google")]
async fn confirmed_with_google(world: &mut Accounts, address: String) {
    world.register(&address, AccountId::mint()).await;
    let name = PersonName::from("Sam Someone").expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

#[given(expr = "the old site's password for {string} was {string}")]
fn the_old_sites_password(world: &mut Accounts, address: String, password: String) {
    world.old_site_passwords.push((address, password));
}

// Kept with the old site's hash of the password the old site had for it, imported as the site
// imports one, which is what an account brought over is kept with.
#[given(expr = "{string} has an account brought over from the old site")]
async fn brought_over_from_the_old_site(world: &mut Accounts, address: String) {
    let password = world
        .old_site_passwords
        .iter()
        .find(|(at, _)| *at == address)
        .map(|(_, password)| password.clone())
        .unwrap_or_else(|| panic!("The old site had no password for {address}."));
    let imported = world
        .hasher_for_signing_in()
        .import(&old_hash_of(&password))
        .await
        .expect("imported");
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::from("Sam Someone").expect("a name"),
        &EmailAddress::from(&address).expect("an email address"),
        &world.hash(&address),
        &imported,
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

#[given(expr = "the account for {string} is moved to {string} while a password is checked")]
async fn moved_while_checking(world: &mut Accounts, address: String, to: String) {
    let hash = world.hash(&to);
    let moved_to = EmailAddress::from(&to).expect("an email address");
    world
        .changed_while_checking(&address, |account, at| {
            account
                .change_email_address(&moved_to, &hash, at)
                .expect("moved");
        })
        .await;
}

#[given(expr = "the account for {string} is forgotten while a password is checked")]
async fn forgotten_while_checking(world: &mut Accounts, address: String) {
    world
        .changed_while_checking(&address, |account, at| account.forget(at))
        .await;
}

#[given(
    expr = "the password of the account for {string} is changed to {string} while a password is checked"
)]
async fn changed_while_checking(world: &mut Accounts, address: String, password: String) {
    let hash = world
        .hasher_for_signing_in()
        .hash(&password)
        .await
        .expect("hashed");
    world
        .changed_while_checking(&address, |account, at| {
            account.set_new_password(&hash, at).expect("changed");
        })
        .await;
}

// Signing in ---------------------------------------------------------------------------------

#[given(expr = "signing in as {string} with the password {string} is sent")]
#[when(expr = "signing in as {string} with the password {string} is sent")]
async fn signing_in_is_sent(world: &mut Accounts, address: String, password: String) {
    let command = world.sign_in(&address, &password);
    let outcome = world.mediator().send(command).await;
    world.signed_in(outcome);
}

#[given(expr = "{int} signings in as {string} with the password {string}")]
fn signings_in(world: &mut Accounts, many: usize, address: String, password: String) {
    for _ in 0..many {
        world.waiting.push((address.clone(), password.clone()));
    }
}

// Each in a request of its own, all underway at once: the signings in with a password and those
// with Google that are waiting.
#[when(expr = "they are sent at once")]
async fn sent_at_once(world: &mut Accounts) {
    send_waiting(world).await;
}

pub async fn send_waiting(world: &mut Accounts) {
    type Sending<'a> = std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<AccountId, Failure>> + Send + 'a>,
    >;
    let with_passwords: Vec<SignIn> = world
        .waiting
        .iter()
        .map(|(address, password)| world.sign_in(address, password))
        .collect();
    let with_google: Vec<_> = (0..world.google_waiting)
        .map(|_| world.sign_in_with_google())
        .collect();
    let mediator = world.mediator();
    let mut sendings: Vec<Sending<'_>> = Vec::new();
    for command in with_passwords {
        sendings.push(Box::pin(mediator.send(command)));
    }
    for command in with_google {
        sendings.push(Box::pin(mediator.send(command)));
    }
    let outcomes = futures::future::join_all(sendings).await;
    world.answers.clear();
    for outcome in outcomes {
        world.signed_in(outcome);
    }
}

// What came of it -----------------------------------------------------------------------------

#[then(expr = "it is answered with the account for {string}")]
async fn answered_with(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    assert_eq!(world.answers.last(), Some(&Some(id)), "{:?}", world.failure);
}

#[then(expr = "each of them is answered with the account for {string}")]
async fn each_answered_with(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    assert_eq!(
        world.answers.len(),
        world.waiting.len() + world.google_waiting
    );
    assert!(
        world
            .answers
            .iter()
            .all(|answer| answer.as_ref() == Some(&id)),
        "They were answered {:?}.",
        world.answers
    );
}

#[then(expr = "the last thing the account for {string} recorded is its signing in")]
async fn last_recorded_is_signing_in(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let events = world.events_of(&id).await;
    assert_eq!(
        events.last().map(|(_, name, _)| name.as_str()),
        Some("account-signed-in")
    );
}

#[then(expr = "a password was checked against a hash")]
fn a_password_was_checked(world: &mut Accounts) {
    assert!(world.argon2().asked() > 0, "No password was checked.");
}

#[then(expr = "the account for {string} no longer has the old site's hash of its password")]
async fn no_longer_the_old_hash(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    let hash = account.password_hash().expect("a password hash");
    assert!(!hash.starts_with(IMPORTED), "It is still the old site's.");
}

#[then(expr = "the account for {string} still has the old site's hash of its password")]
async fn still_the_old_hash(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    let hash = account.password_hash().expect("a password hash");
    assert!(
        hash.starts_with(IMPORTED),
        "It is no longer the old site's."
    );
}
