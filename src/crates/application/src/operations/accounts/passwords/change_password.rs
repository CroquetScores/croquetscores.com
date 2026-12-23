//! Changing a password with the one the account has now: the account the reader is signed in to,
//! the password it has now, the new one typed twice, and the language and website to tell its
//! address from.
//!
//! It names the account the reader is signed in to, never one they chose, so nothing anybody asks
//! with can change another account's password.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::password::Password;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::passwords::set_new_password::keys_revoked_in;
use crate::operations::accounts::passwords::unless_breached::unless_breached;
use crate::ports::accounts::breached_passwords::BreachedPasswords;
use crate::ports::accounts::password_hasher::PasswordHasher;
use crate::ports::database::transactions::Transactions;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::events::event_store::EventStore;

// The email the account's address is sent, so that an owner who did not change the password finds
// out.
const PASSWORD_CHANGED: &str = "Email.PasswordChanged";
// The same, for an account whose keys changing it revoked, which says so too: the page it was
// changed on goes to the profile, which says nothing of it, and an app using a key has stopped.
// A kind of its own rather than a line added in, since an email is a piece of writing, translated
// whole (email_writer.rs).
const PASSWORD_CHANGED_KEYS_REVOKED: &str = "Email.PasswordChangedKeysRevoked";

/// Changing the password of `account`, from `current_password` to `password`. Its `Debug` leaves
/// the passwords out, since they must not be written anywhere a request is.
pub struct ChangePassword {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// The password the account has now, as it was typed.
    pub current_password: String,
    /// The new password, as it was typed.
    pub password: String,
    /// The new password typed again.
    pub password_confirmation: String,
    /// The language to tell the account's address in: one the site speaks, chosen by the web layer
    /// from what the reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl std::fmt::Debug for ChangePassword {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangePassword")
            .field("stamp", &self.stamp)
            .field("account", &self.account)
            .field("language", &self.language)
            .field("website", &self.website)
            .finish_non_exhaustive()
    }
}

impl ChangePassword {
    /// A change of password, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        current_password: impl Into<String>,
        password: impl Into<String>,
        password_confirmation: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            current_password: current_password.into(),
            password: password.into(),
            password_confirmation: password_confirmation.into(),
            language: language.into(),
            website: website.into(),
        }
    }
}

impl Command for ChangePassword {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    // As setting a new password does, because its handler has to ask Have I Been Pwned about the
    // new password partway through, and a transaction held open across that request holds a
    // connection with it.
    fn runs_its_own_transactions(&self) -> bool {
        true
    }
}

/// What a change of password must carry, asked on the way in: a new password the rules setting one
/// asks allow, since it is the same password, typed the same twice.
///
/// Nothing about the password the account has now is asked here: whether it is the account's needs
/// the account, which a validator cannot read. Neither is whether the new one has been breached,
/// which the handler asks once the one the account has now has matched.
#[derive(Debug, Default)]
pub struct ChangePasswordValidator;

impl CommandValidator for ChangePasswordValidator {
    type Command = ChangePassword;

    fn validate(&self, command: &ChangePassword) -> Vec<BrokenRule> {
        match Password::new(&command.password) {
            Err(failure) => vec![BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["password".into()],
            }],
            // Asked only once the password itself is sound, for the reason setting a new password
            // gives: two messages about one piece of typing, and the second not the one to act on.
            Ok(password) if password.reveal() != trim(&command.password_confirmation) => {
                vec![BrokenRule {
                    code: "Password.ConfirmationDiffers",
                    fields: vec!["passwordConfirmation".into()],
                }]
            }
            Ok(_) => Vec::new(),
        }
    }
}

/// What changing a password is done by.
pub struct ChangePasswordHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    passwords: Arc<dyn PasswordHasher>,
    queue: Arc<dyn EmailQueue>,
    transactions: Arc<dyn Transactions>,
    breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangePasswordHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangePasswordHandler")
            .finish_non_exhaustive()
    }
}

/// What changing a password is done with.
pub struct ChangingWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// What checks the password the account has now, and hashes the new one.
    pub passwords: Arc<dyn PasswordHasher>,
    /// Where the email telling the account's address waits to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// Where the transactions changing runs are begun.
    pub transactions: Arc<dyn Transactions>,
    /// Where the new password is asked about.
    pub breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangingWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangingWith")
            .finish_non_exhaustive()
    }
}

fn wrong_password() -> Failure {
    Box::new(Refused::new(
        "ChangePassword.WrongPassword",
        "That is not the password the account has now.",
    ))
}

impl<E: EventStore<Event = Event>> ChangePasswordHandler<E> {
    /// Changing a password, done with `with`.
    #[must_use]
    pub fn new(with: ChangingWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            passwords: with.passwords,
            queue: with.queue,
            transactions: with.transactions,
            breached: with.breached,
        }
    }

    // The account, where it is one the store has and has not forgotten. A reader signed in to an
    // account the store has never heard of, or one forgotten since, has no password to give:
    // refused as a wrong one is.
    async fn account(&self, id: &AccountId) -> Result<Account, Failure> {
        self.accounts
            .load(id)
            .await?
            .filter(|account| !account.forgotten())
            .ok_or_else(wrong_password)
    }

    // The hash the account's password is kept as, where the password given is the one it has now.
    async fn hash_whose_password_is(
        &self,
        command: &ChangePassword,
        id: &AccountId,
    ) -> Result<Option<String>, Failure> {
        let account = self.account(id).await?;
        let checked = self
            .passwords
            .check(trim(&command.current_password), account.password_hash())
            .await?;
        if !checked.matches {
            return Err(wrong_password());
        }
        Ok(account.password_hash().map(str::to_owned))
    }

    async fn write(
        &self,
        command: &ChangePassword,
        id: &AccountId,
        website: Website,
        checked: Option<&str>,
        hash: &str,
    ) -> Result<AccountId, Failure> {
        // The password was checked against `checked` before the transaction was begun, and is not
        // checked again in it, since checking is slow on purpose: a hash that has changed since
        // was changed by somebody else, and the password given is no longer known to be the one
        // it has, so it is refused as a wrong one.
        let mut account = self.account(id).await?;
        if account.password_hash() != checked {
            return Err(wrong_password());
        }
        let at = command.stamp().requested_at();
        account.set_new_password(hash, at).map_err(as_refusal)?;
        let kind = if keys_revoked_in(account.recorded()) > 0 {
            PASSWORD_CHANGED_KEYS_REVOKED
        } else {
            PASSWORD_CHANGED
        };
        self.accounts.save(&mut account).await?;
        self.queue
            .queue(EmailToQueue {
                kind: kind.to_owned(),
                to: account.email_address().as_str().to_owned(),
                account: Some(id.clone()),
                reply_to: None,
                language: command.language.clone(),
                website: website.host().to_owned(),
                fill: BTreeMap::new(),
                link_works_until: None,
                queued_at: at,
            })
            .await?;
        Ok(id.clone())
    }
}

/// Changing the password of the account the reader is signed in to, with the one it has now.
///
/// The one it has now is checked first, as signing in checks it, and a wrong one is refused before
/// anything is asked about the new one: a reader guessing at the password would otherwise have the
/// site ask another site about every guess.
///
/// It runs in three steps, as setting a new password does: the account is read and the password
/// checked in a read-only transaction that is over before Have I Been Pwned is asked, the asking
/// and the hashing hold nothing open, and the writing is a transaction of its own. The account is
/// read again as it is written, and refused where its password is no longer the one checked, so
/// that a password changed elsewhere meanwhile is not replaced by somebody who no longer knows it.
///
/// The account's address is told, so that an owner who did not change the password finds out.
/// Every link to set a password made strictly before now is spent by it without anything being
/// written for them, since a link is worth nothing made strictly before the password was last set.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangePasswordHandler<E> {
    type Command = ChangePassword;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `EventStore::append_events` does, as each says an
    /// implementation may. Otherwise never in practice: only where `Account::email_address` or
    /// `Account::set_new_password` does, and each says why it does not.
    async fn handle(&self, command: &ChangePassword) -> Result<AccountId, Failure> {
        // Asked first, since the email telling the address is written from the website.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "Changing a password was asked from a website that is not the site's.",
            )
        })?;
        let id = AccountId::from_str(&command.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;

        let mut checked = None;
        self.transactions
            .in_read_only_transaction(Box::pin(async {
                checked = self.hash_whose_password_is(command, &id).await?;
                Ok(())
            }))
            .await?;

        // Asked with no connection held, and refused as a password too short is, because it is the
        // same thing to whoever typed it.
        unless_breached(self.breached.as_ref(), &command.password).await?;

        // Hashed before the transaction is begun, for the reason the asking is. Made from what the
        // validator has already found sound, so it does not refuse here.
        let password = Password::new(&command.password).map_err(as_refusal)?;
        let hash = self.passwords.hash(password.reveal()).await?;

        let mut answer = None;
        self.transactions
            .in_transaction(Box::pin(async {
                answer = Some(
                    self.write(command, &id, website, checked.as_deref(), &hash)
                        .await?,
                );
                Ok(())
            }))
            .await?;
        answer.ok_or_else(|| "Changing the password answered with no account.".into())
    }
}
