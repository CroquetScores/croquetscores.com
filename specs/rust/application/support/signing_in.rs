//! The steps of signing in with an email address and a password, over the world of the
//! application's features about accounts: signings in sent through the mediator signing in is stood
//! up in, over accounts kept straight to the store, as they would be by registering and confirming,
//! with their passwords hashed by the application's own hasher, which checks today's hashes and the
//! old site's. Included by the steps of signing in.
use std::sync::{Arc, Mutex};

use croquetscores_application::failure::Failure;
use croquetscores_application::operations::accounts::sign_in::SignIn;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, WhileChecking, code_of};

impl Accounts {
    fn while_checking(&self) -> Arc<Mutex<Option<WhileChecking>>> {
        Arc::clone(&self.while_checking.0)
    }

    /// `change` made to the account at `address` while the next password is checked, and kept in a
    /// request of its own, as a request that reached it in the meantime would keep it.
    ///
    /// # Panics
    ///
    /// Where no account is found at `address`, or nothing keeps accounts, as `changed_later` says;
    /// or where the lock on what is done while checking is poisoned.
    async fn changed_while_checking(
        &mut self,
        address: &str,
        change: impl FnOnce(&mut Account, ReadOnlyDate),
    ) {
        let done = self.changed_later(address, change).await;
        *self.while_checking().lock().expect("what is done") = Some(done);
    }

    /// `change` made to the account at `address`, to be kept later in a request of its own, as a
    /// request that reached it in the meantime would keep it.
    ///
    /// # Panics
    ///
    /// Where no account is found at `address`, or nothing keeps accounts. What it gives back
    /// panics, once awaited, where keeping the change fails.
    pub async fn changed_later(
        &mut self,
        address: &str,
        change: impl FnOnce(&mut Account, ReadOnlyDate),
    ) -> WhileChecking {
        let mut account = self.the_account_at(address).await;
        change(&mut account, self.moment());
        let id = account.id().clone();
        let expected = account.expected_version();
        let events = account.recorded().to_vec();
        let keeping = self.keeping();
        Box::pin(async move {
            keeping.append(&id, expected, &events).await.expect("kept");
        })
    }

    fn sign_in(&self, address: &str, password: &str) -> SignIn {
        SignIn::new(address, password, self.moment())
    }

    /// Kept for the scenario to look at: the account answered with, or the code it was refused
    /// with.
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
}

// What is there already -----------------------------------------------------------------------

/// Gives the account at `address` the password `password`, hashed as the application hashes one.
///
/// # Panics
///
/// Where the account refuses the new password, or no account is found at `address`, or nothing
/// keeps accounts; or where no part of the application that hashes passwords has been stood up, or
/// the hasher fails. Otherwise never in practice: only where `Account::set_new_password` does, and
/// it says why it does not.
#[given(expr = "the password of the account for {string} is {string}")]
async fn the_password_is(world: &mut Accounts, address: String, password: String) {
    let hash = world.passwords().hash(&password).await.expect("hashed");
    let account = world.the_account_at(&address).await;
    world.account = Some(account);
    world
        .change(|account, at| account.set_new_password(&hash, at).expect("set"))
        .await;
}

/// As signing in with Google leaves one: confirmed, and given no password.
///
/// # Panics
///
/// Where `address` is not an email address, confirming is refused, or nothing keeps accounts. Where
/// `Accounts::register` does, as it says. Otherwise never in practice: only where
/// `Account::confirm` does, and it says why it does not.
#[given(expr = "{string} has an account, confirmed with Google")]
async fn confirmed_with_google(world: &mut Accounts, address: String) {
    world.register(&address, AccountId::mint()).await;
    let name = PersonName::new("Sam Someone").expect("a name");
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
/// Brings the account at `address` over from the old site.
///
/// # Panics
///
/// Where the scenario said of no password the old site had for `address`, or `address` is not an
/// email address; or where nothing keeps accounts, or importing the hash fails. Otherwise never in
/// practice: only where `Account::bring_over` does, and it says why it does not.
#[given(expr = "{string} has an account brought over from the old site")]
async fn brought_over_from_the_old_site(world: &mut Accounts, address: String) {
    let (_, password) = world
        .old_site_passwords
        .iter()
        .find(|(at, _)| *at == address)
        .unwrap_or_else(|| panic!("The old site had no password for {address}."));
    let password = password.clone();
    let imported = world.keeping().brought_over_with(&password).await;
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::new("Sam Someone").expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        &imported,
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

/// Moves the account at `address` to `to` while the next password is checked.
///
/// # Panics
///
/// Where `to` is not an email address, or moving is refused; or where the change cannot be made, as
/// `changed_while_checking` says. What is kept later panics where keeping it fails. Otherwise never
/// in practice: only where `Account::change_email_address` does, and it says why it does not.
#[given(expr = "the account for {string} is moved to {string} while a password is checked")]
async fn moved_while_checking(world: &mut Accounts, address: String, to: String) {
    let hash = world.hash(&to);
    let moved_to = EmailAddress::new(&to).expect("an email address");
    world
        .changed_while_checking(&address, |account, at| {
            account
                .change_email_address(&moved_to, &hash, at)
                .expect("moved");
        })
        .await;
}

/// Forgets the account at `address` while the next password is checked.
///
/// # Panics
///
/// Where the change cannot be made, as `changed_while_checking` says. What is kept later panics
/// where keeping it fails. Otherwise never in practice: only where `Account::forget` does, and it
/// says why it does not.
#[given(expr = "the account for {string} is forgotten while a password is checked")]
async fn forgotten_while_checking(world: &mut Accounts, address: String) {
    world
        .changed_while_checking(&address, Account::forget)
        .await;
}

/// Changes the password of the account at `address` to `password` while the next password is
/// checked.
///
/// # Panics
///
/// Where the account refuses the new password, or the change cannot be made, as
/// `changed_while_checking` says; or where no part of the application that hashes passwords has
/// been stood up, or the hasher fails. What is kept later panics where keeping it fails. Otherwise
/// never in practice: only where `Account::set_new_password` does, and it says why it does not.
#[given(
    expr = "the password of the account for {string} is changed to {string} while a password is checked"
)]
async fn changed_while_checking(world: &mut Accounts, address: String, password: String) {
    let hash = world.passwords().hash(&password).await.expect("hashed");
    world
        .changed_while_checking(&address, |account, at| {
            account.set_new_password(&hash, at).expect("changed");
        })
        .await;
}

// Signing in ---------------------------------------------------------------------------------

/// Sends a signing in as `address` with `password`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
#[given(expr = "signing in as {string} with the password {string} is sent")]
#[when(expr = "signing in as {string} with the password {string} is sent")]
async fn signing_in_is_sent(world: &mut Accounts, address: String, password: String) {
    let command = world.sign_in(&address, &password);
    let outcome = world.mediator().send(command).await;
    world.signed_in(outcome);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{int} signings in as {string} with the password {string}")]
fn signings_in(world: &mut Accounts, many: usize, address: String, password: String) {
    for _ in 0..many {
        world.waiting.push((address.clone(), password.clone()));
    }
}

// Each in a request of its own, all underway at once: the signings in with a password and those
// with Google that are waiting.
/// Sends every signing in waiting at once.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
#[when(expr = "they are sent at once")]
async fn sent_at_once(world: &mut Accounts) {
    send_waiting(world).await;
}

/// Sends every signing in waiting, with a password or with Google, each in a request of its own
/// and all at once.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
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

/// Checks the last signing in was answered with the account at `address`.
///
/// # Panics
///
/// Where it was answered with another, or refused; or where no account is found at `address`, or
/// nothing keeps accounts.
#[then(expr = "it is answered with the account for {string}")]
async fn answered_with(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    assert_eq!(world.answers.last(), Some(&Some(id)), "{:?}", world.failure);
}

/// Checks each signing in sent at once was answered with the account at `address`.
///
/// # Panics
///
/// Where another number were answered, or any was answered with another account or refused; or
/// where no account is found at `address`, or nothing keeps accounts.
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

/// Checks the last thing the account at `address` recorded is its signing in.
///
/// # Panics
///
/// Where it recorded something else last, or nothing; or where no account is found at `address`, or
/// nothing keeps accounts, or reading its events fails.
#[then(expr = "the last thing the account for {string} recorded is its signing in")]
async fn last_recorded_is_signing_in(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let events = world.events_of(&id).await;
    assert_eq!(
        events.last().map(|(name, _)| name.as_str()),
        Some("account-signed-in")
    );
}

/// Checks a password was checked against a hash.
///
/// # Panics
///
/// Where none was; or where nothing keeps accounts, or the application's password hasher has not
/// been stood up.
#[then(expr = "a password was checked against a hash")]
fn a_password_was_checked(world: &mut Accounts) {
    assert!(
        world.keeping().passwords_checked() > 0,
        "No password was checked."
    );
}

/// Checks the account at `address` no longer has the old site's hash of its password.
///
/// # Panics
///
/// Where it still has it, or has no password; or where no account is found at `address`, or nothing
/// keeps accounts.
#[then(expr = "the account for {string} no longer has the old site's hash of its password")]
async fn no_longer_the_old_hash(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    let hash = account.password_hash().expect("a password hash");
    assert!(
        !world.keeping().is_the_old_sites(hash),
        "It is still the old site's."
    );
}

/// Checks the account at `address` still has the old site's hash of its password.
///
/// # Panics
///
/// Where it no longer has it, or has no password; or where no account is found at `address`, or
/// nothing keeps accounts.
#[then(expr = "the account for {string} still has the old site's hash of its password")]
async fn still_the_old_hash(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await;
    let hash = account.password_hash().expect("a password hash");
    assert!(
        world.keeping().is_the_old_sites(hash),
        "It is no longer the old site's."
    );
}
