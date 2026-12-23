//! Signing in with Google: what Google said about the reader, answered with the account signed in
//! to.
//!
//! What it carries has been checked to be Google's by whatever took it from Google; nothing here
//! could tell. It carries no request id, for the reason signing in with a password does not:
//! signing in again is a second signing in. Linking and making an account are safe to ask twice,
//! since the second finds the Google account linked.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountError, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::profile::accounts_by_address::{HoldsAccount, ReservesAddress};
use crate::ports::email::email_address_hasher::EmailAddressHasher;
use crate::ports::events::event_store::EventStore;

/// Signing in as the reader Google knows as `subject`.
#[derive(Debug)]
pub struct SignInWithGoogle {
    stamp: Stamp,
    /// What Google knows the reader by.
    pub subject: String,
    /// The email address Google gives for them.
    pub email_address: String,
    /// Whether Google has verified it.
    pub email_address_verified: bool,
    /// What Google calls them, where it says: refused only where a name is needed.
    pub name: Option<String>,
}

impl SignInWithGoogle {
    /// A signing in with what Google said, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        subject: impl Into<String>,
        email_address: impl Into<String>,
        email_address_verified: bool,
        name: Option<impl Into<String>>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            subject: subject.into(),
            email_address: email_address.into(),
            email_address_verified,
            name: name.map(Into::into),
        }
    }
}

impl Command for SignInWithGoogle {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Where accounts are found by the Google account linked to them.
#[async_trait]
pub trait AccountsByGoogleAccount: Send + Sync + 'static {
    /// The account the Google account `subject` is linked to, where it is linked to one.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn find(&self, subject: &str) -> Result<Option<AccountId>, Failure>;
}

/// What the accounts found by their address are asked for, by signing in with Google.
pub trait AccountsByAddressForGoogle: ReservesAddress + HoldsAccount {}

impl<T: ReservesAddress + HoldsAccount> AccountsByAddressForGoogle for T {}

/// What signing in with Google is done by.
pub struct SignInWithGoogleHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn AccountsByAddressForGoogle>,
    by_google: Arc<dyn AccountsByGoogleAccount>,
    addresses: Arc<dyn EmailAddressHasher>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SignInWithGoogleHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignInWithGoogleHandler")
            .finish_non_exhaustive()
    }
}

/// What signing in with Google is done with.
pub struct SigningInWithGoogleWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// The accounts found by their address, which an address is reserved in and an account held.
    pub by_address: Arc<dyn AccountsByAddressForGoogle>,
    /// The accounts found by their Google account.
    pub by_google: Arc<dyn AccountsByGoogleAccount>,
    /// What hashes an address for a new account's events.
    pub addresses: Arc<dyn EmailAddressHasher>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SigningInWithGoogleWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SigningInWithGoogleWith")
            .finish_non_exhaustive()
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

fn account_refused(failure: AccountError) -> Failure {
    as_refusal(failure).into()
}

impl<E: EventStore<Event = Event>> SignInWithGoogleHandler<E> {
    /// Signing in with Google, done with `with`.
    #[must_use]
    pub fn new(with: SigningInWithGoogleWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            by_address: with.by_address,
            by_google: with.by_google,
            addresses: with.addresses,
        }
    }

    // The account `id`, which a read model has already shown to be there. Having no events is then a
    // broken database or a request that raced a deletion, not something to tell whoever asked, so
    // it fails plainly rather than with a code a page would show.
    async fn load(&self, id: &AccountId) -> Result<Account, Failure> {
        self.accounts
            .load(id)
            .await?
            .ok_or_else(|| format!("The account {id} has no events.").into())
    }

    // Signs in to `linked`, the account the Google account is linked to, unless it is forgotten.
    // Held before it is loaded, as one found by its address is held by reserving it, so that
    // signings in at once take turns with the account whichever way each found it. Forgotten while
    // this waited its turn, the Google account would be linked to nothing if it were looked for
    // now, so it is carried on with as one linked to nothing is, and gets a new account at its
    // address.
    async fn sign_in_to(
        &self,
        linked: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<Option<AccountId>, Failure> {
        self.by_address.hold(linked).await?;
        let mut account = self.load(linked).await?;
        if account.forgotten() {
            return Ok(None);
        }
        account.sign_in(at).map_err(account_refused)?;
        self.accounts.save(&mut account).await?;
        Ok(Some(account.id().clone()))
    }

    // Asked only where a name is needed: an account already called something keeps what it is
    // called, and Google's name for the reader is not wanted.
    fn name_of(command: &SignInWithGoogle) -> Result<PersonName, Failure> {
        let given = command
            .name
            .as_deref()
            .map_or_else(Default::default, str::trim);
        if given.is_empty() {
            return Err(refused(
                "SignInWithGoogle.NameMissing",
                "Google gave no name, and the account needs one.",
            ));
        }
        PersonName::new(given).map_err(|broken| as_refusal(broken).into())
    }
}

/// Signing in with Google.
///
/// A Google account already linked signs in to its account, found by its subject alone. One not
/// linked is matched by its email address, but only an address Google has verified: that is what
/// makes it the reader's as surely as following a link sent there would, and one it has not
/// verified proves nothing, so it is refused before anything is looked up. The account at the
/// address is linked, unless it is linked to another Google account already, and confirmed if it
/// was not. An address with no account gets one.
///
/// Whoever holds the address is found by reserving it, as registering does, rather than by looking
/// and then writing: between a look that found nothing and the writing after it, another request
/// could have made an account there. Reserving holds the account until the request is done, and one
/// found by its Google account is held the same way, so that signings in at once, as from a double
/// click, take turns with it rather than each changing it from where it stood before any began.
///
/// An account made or confirmed here is given no password: its owner signs in with Google, and sets
/// one of their own, if they want one, by asking to set a password.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for SignInWithGoogleHandler<E> {
    type Command = SignInWithGoogle;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash` or `EventStore::append_events` does, as each says an
    /// implementation may. Otherwise never in practice: only where `Account::confirm`,
    /// `Account::link_google_account`, `Account::register` or `Account::sign_in` does, and each
    /// says why it does not.
    async fn handle(&self, command: &SignInWithGoogle) -> Result<AccountId, Failure> {
        let at = command.stamp().requested_at();
        if !command.email_address_verified {
            return Err(refused(
                "SignInWithGoogle.EmailAddressNotVerified",
                "Google has not verified the email address.",
            ));
        }

        if let Some(linked) = self.by_google.find(&command.subject).await?
            && let Some(signed_in) = self.sign_in_to(&linked, at).await?
        {
            return Ok(signed_in);
        }

        let address = EmailAddress::new(&command.email_address).map_err(as_refusal)?;
        let id = AccountId::mint();
        let holder = self.by_address.reserve(&address, &id).await?;
        let mut account = if holder == id {
            Account::register(id, &address, &self.addresses.hash(&address), at)
        } else {
            self.load(&holder).await?
        };

        // Looked for again now that the account at the address is held: a signing in that looked
        // before another had linked the Google account, to an account at another address, finds
        // it linked here, and signs in to that one, as it would have had it looked a moment later.
        if let Some(linked) = self.by_google.find(&command.subject).await?
            && linked != *account.id()
            && let Some(signed_in) = self.sign_in_to(&linked, at).await?
        {
            return Ok(signed_in);
        }

        if !account.confirmed() {
            account
                .confirm(&Self::name_of(command)?, None, at)
                .map_err(account_refused)?;
        }
        // Whoever holds the address for now does not get to add a second Google account, and the
        // account is what refuses it. This one linked already is not a second: a signing in that
        // looked before another had linked it finds it here, and the account links it again by
        // recording nothing.
        account
            .link_google_account(&command.subject, at)
            .map_err(|failure| match failure {
                AccountError::GoogleAccountAlreadyLinked => refused(
                    "SignInWithGoogle.LinkedToAnother",
                    "The account is linked to another Google account.",
                ),
                other => account_refused(other),
            })?;
        account.sign_in(at).map_err(account_refused)?;
        self.accounts.save(&mut account).await?;
        Ok(account.id().clone())
    }
}
