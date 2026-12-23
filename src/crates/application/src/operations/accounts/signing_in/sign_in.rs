//! Signing in: an email address and a password, by nobody signed in, answered with the account
//! signed in to.
//!
//! It is a command rather than a query because signing in is recorded on the account, and because
//! an account whose password is still an imported hash has its hash made again today's way the
//! first time it signs in, the first moment the password is to hand.
//!
//! It has no rules of its own, and no validator. A password too short for the site's rules is still
//! somebody's guess at somebody's password, and answering "that is not long enough" rather than
//! "that did not work" would say which guesses are worth making. So everything that is not the
//! right password is refused the one way, by the handler.
//!
//! It carries no request id. Nothing it does could happen twice by being asked twice: signing in
//! again records a second signing in, which is what a second signing in is.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::profile::accounts_by_address::{
    FindsAccountByAddress, HoldsAccount,
};
use crate::ports::accounts::password_hasher::PasswordHasher;
use crate::ports::events::event_store::EventStore;

/// Signing in as `email_address` with `password`. Its `Debug` leaves the password out, since it
/// must not be written anywhere a request is, and the email address, which is the person's own.
pub struct SignIn {
    stamp: Stamp,
    /// The email address, as it was typed.
    pub email_address: String,
    /// The password, as it was typed.
    pub password: String,
}

impl std::fmt::Debug for SignIn {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignIn")
            .field("stamp", &self.stamp)
            .finish_non_exhaustive()
    }
}

impl SignIn {
    /// A signing in, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        email_address: impl Into<String>,
        password: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            email_address: email_address.into(),
            password: password.into(),
        }
    }
}

impl Command for SignIn {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What the accounts found by their address are asked for, by signing in.
pub trait AccountsByAddressForSigningIn: FindsAccountByAddress + HoldsAccount {}

impl<T: FindsAccountByAddress + HoldsAccount> AccountsByAddressForSigningIn for T {}

/// What signing in is done by.
pub struct SignInHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn AccountsByAddressForSigningIn>,
    passwords: Arc<dyn PasswordHasher>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SignInHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignInHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> SignInHandler<E> {
    /// Signing in to `accounts`, found in `by_address`, with passwords checked by `passwords`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        by_address: Arc<dyn AccountsByAddressForSigningIn>,
        passwords: Arc<dyn PasswordHasher>,
    ) -> Self {
        Self {
            accounts,
            by_address,
            passwords,
        }
    }

    // The address given, where it is one, and the account it belongs to, where it has one.
    //
    // Every signing in does the same lookups whatever it was given, so that how long the answer
    // took says as little as the answer does: an address that breaks its own rules is looked up as
    // one nobody can register, and an address with no account has an account nobody has loaded.
    // What is left to tell them apart is reading an account's events where it has some, which is
    // small beside checking the password, slow on purpose and done for every one of them.
    async fn account_for(
        &self,
        given: &str,
    ) -> Result<(Option<EmailAddress>, Option<Account>), Failure> {
        let address = EmailAddress::new(given).ok();
        let looked_up = match &address {
            Some(address) => address.clone(),
            None => EmailAddress::new(NOBODYS).map_err(as_refusal)?,
        };
        let id = self
            .by_address
            .find(&looked_up)
            .await?
            .unwrap_or_else(AccountId::mint);
        let account = self.accounts.load(&id).await?;
        Ok((address.clone(), account.filter(|_| address.is_some())))
    }
}

// An address on a domain that cannot exist, so that nobody reads mail there or could confirm an
// account at it.
const NOBODYS: &str = "nobody@nowhere.invalid";

// One code, because one answer: which of the several reasons it was is exactly what must not be
// said.
fn refusal() -> Failure {
    Box::new(Refused::new(
        "SignIn.Failed",
        "That email address and password do not sign in to anything.",
    ))
}

/// Signing in with an email address and a password.
///
/// A wrong password, an address with no account, and an account that has been forgotten are
/// refused alike and take alike. The password is checked against a hash whether or not there is an
/// account to check it against, because checking is slow on purpose and an answer that came back
/// sooner for an address with none would say the address has none. That is what a hasher asked to
/// check against no hash is for. A forgotten account needs nothing of its own: it is not found by
/// its address any more, so it arrives as an address with no account does.
///
/// The account is held before it is read to be signed in to, so that signings in to one account at
/// once take turns with it, whichever way each signs in: each is recorded on the account, and two that read it before either had
/// recorded anything would be kept at the same version, and all but one refused for it. It is held
/// only once the password has matched, and read again when it is: held while the password is
/// checked, every wrong guess at an address would keep the account from everybody else for as long
/// as a check takes, which would answer guesses at an address with an account one after another and
/// at one with none all together, and say which addresses have accounts. An account moved or
/// forgotten while it was not held is refused, and a hash that changed is checked again. What else
/// changes an account does not hold it, so a change kept between the holding and the keeping
/// refuses the signing in for concurrency, as it would any command racing it.
///
/// An account whose hash is still an imported one has it made again today's way as it signs in.
/// The hasher says when that is wanted; nothing here knows how a hash is made.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for SignInHandler<E> {
    type Command = SignIn;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Account::hash_password_again` or `Account::sign_in` does, and each
    /// says why it does not.
    async fn handle(&self, command: &SignIn) -> Result<AccountId, Failure> {
        let at = command.stamp().requested_at();
        let password = trim(&command.password);
        let (address, found) = self.account_for(&command.email_address).await?;
        let mut checked = self
            .passwords
            .check(password, found.as_ref().and_then(Account::password_hash))
            .await?;
        let (Some(address), Some(found)) = (address, found.filter(|_| checked.matches)) else {
            return Err(refusal());
        };

        self.by_address.hold(found.id()).await?;
        // Moved to another address while it was not held, or forgotten, which takes it from its
        // address too: the address given no longer signs in to it, and is refused as any address
        // with no account is.
        if self.by_address.find(&address).await?.as_ref() != Some(found.id()) {
            return Err(refusal());
        }
        let Some(mut account) = self.accounts.load(found.id()).await? else {
            return Err(refusal());
        };
        if account.password_hash() != found.password_hash() {
            checked = self
                .passwords
                .check(password, account.password_hash())
                .await?;
            if !checked.matches {
                return Err(refusal());
            }
        }

        // The account's own refusal for an address nobody has shown they read. Nothing reaches it
        // by the ordinary way in, since an account has no password until somebody confirms its
        // address with one; it is the account's all the same, for whatever reaches it another way.
        account.sign_in(at).map_err(as_refusal)?;
        if checked.remake {
            let hash = self.passwords.hash(password).await?;
            account.hash_password_again(&hash, at).map_err(as_refusal)?;
        }
        self.accounts.save(&mut account).await?;
        Ok(account.id().clone())
    }
}
