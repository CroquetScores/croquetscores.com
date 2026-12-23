//! Somebody known to the site by an email address. Registered with nothing but the address, and
//! given a name and a password only once somebody has shown they read mail there; or brought
//! over by the import already named, confirmed and with an imported hash of their password.
//!
//! Every event it records gives the account's own id as its cause: nobody but whoever the account
//! is can register it, confirm it, sign in to it, give it a password or have it forgotten. Its
//! roles are the exception, given and taken away by somebody else, and so caused by whoever that
//! was.

// The parts, a module for each.
mod applying;
mod made;
mod what_it_is;
mod what_it_may_do;
mod who_it_is;

mod api_key_id;
mod id;

pub use api_key_id::{ApiKeyId, ApiKeyKind};
pub use id::{AccountId, AccountKind};

use std::fmt;
use std::str::FromStr;

use super::value_objects::api_key_limits::ApiKeyLimits;
use super::value_objects::api_key_scope::ApiKeyScope;
use super::value_objects::email_address::EmailAddress;
use super::value_objects::person_name::PersonName;
use super::value_objects::role::Role;
use crate::aggregate_root::AggregateRoot;
use crate::events::Number;
use crate::read_only_date::ReadOnlyDate;

/// Why an account will not do what it was asked, or is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    /// The account's email address has not been confirmed.
    NotConfirmed,
    /// The account is forgotten.
    Forgotten,
    /// The account is linked to another Google account.
    GoogleAccountAlreadyLinked,
    /// The account has no such key, which is said the same whoever's key it was, so that asking
    /// cannot tell which keys another account has.
    NoSuchApiKey,
    /// A stream that did not begin by registering the account, or bringing it over, is not an
    /// account's. Here it is found out when the account is rebuilt, and refused.
    NotRegistered,
    /// A kept event says something an account cannot be made from: an address, a name, a role, a
    /// scope, limits or a moment that is not one. Not a code of its own: nothing else refuses
    /// it.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl AccountError {
    /// The code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotConfirmed => "Account.NotConfirmed",
            Self::Forgotten => "Account.Forgotten",
            Self::GoogleAccountAlreadyLinked => "Account.GoogleAccountAlreadyLinked",
            Self::NoSuchApiKey => "Account.NoSuchApiKey",
            Self::NotRegistered => "Account.NotRegistered",
            Self::Unreadable { .. } => "Account.Unreadable",
        }
    }
}

impl fmt::Display for AccountError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for AccountError {}

/// One of an account's keys as the account has it. The key itself is not here, and never was: the
/// account only ever held a hash of it.
///
/// Its `Debug` leaves out the hash, which stands for the key, and the label, which forgetting an
/// account rewrites as the person's own.
#[derive(Clone, PartialEq)]
pub struct ApiKeyOfAccount {
    /// What it is known by, which is not the key.
    pub id: String,
    /// The hash of the key.
    pub key_hash: String,
    /// What its maker called it.
    pub label: String,
    /// What it may do.
    pub scope: ApiKeyScope,
    /// The id of the one tournament it is limited to, or nothing where it is limited to none.
    pub tournament: Option<String>,
    /// How many requests it may make.
    pub limits: ApiKeyLimits,
    /// When it was made.
    pub made_at: ReadOnlyDate,
    /// Whether it has been revoked.
    pub revoked: bool,
}

/// What an account is, as what has happened to it leaves it.
///
/// Its `Debug` writes out what the account decides by, and leaves out what is the person's own or
/// stands for a secret: the email address, the name, the password's hash, the Google account and
/// the addresses asked for.
#[derive(Default)]
pub struct AccountState {
    email_address: Option<EmailAddress>,
    name: Option<PersonName>,
    password_hash: Option<String>,
    registered_at: Option<ReadOnlyDate>,
    password_set_at: Option<ReadOnlyDate>,
    moved_at: Option<ReadOnlyDate>,
    confirmed: bool,
    forgotten: bool,
    google_subject: Option<String>,
    // The moves asked for and not yet made, by the reference each link carries.
    moves_asked: Vec<(String, EmailAddress)>,
    // In the order they were given.
    roles: Vec<Role>,
    // In the order they were made.
    api_keys: Vec<ApiKeyOfAccount>,
}

impl fmt::Debug for ApiKeyOfAccount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApiKeyOfAccount")
            .field("id", &self.id)
            .field("scope", &self.scope)
            .field("tournament", &self.tournament)
            .field("limits", &self.limits)
            .field("made_at", &self.made_at)
            .field("revoked", &self.revoked)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for AccountState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccountState")
            .field("registered_at", &self.registered_at)
            .field("password_set_at", &self.password_set_at)
            .field("moved_at", &self.moved_at)
            .field("confirmed", &self.confirmed)
            .field("forgotten", &self.forgotten)
            .field("roles", &self.roles)
            .field("api_keys", &self.api_keys)
            .finish_non_exhaustive()
    }
}

fn unreadable(what: &str, why: impl fmt::Display) -> AccountError {
    AccountError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn address(written: &str) -> Result<EmailAddress, AccountError> {
    EmailAddress::new(written).map_err(|why| unreadable("the email address", why))
}

fn name(written: &str) -> Result<PersonName, AccountError> {
    PersonName::new(written).map_err(|why| unreadable("the name", why))
}

fn moment(written: &str) -> Result<ReadOnlyDate, AccountError> {
    ReadOnlyDate::from_str(written).map_err(|why| unreadable("the moment", why.code()))
}

fn role(written: &str) -> Result<Role, AccountError> {
    Role::from_str(written).map_err(|_| unreadable("the role", written))
}

// A number as JavaScript's `Number` holds it, which is what limits are made of, since that is how
// they were first kept.
fn limits_of(per_minute: &Number, per_day: &Number) -> Result<ApiKeyLimits, AccountError> {
    let as_number = |number: &Number| number.as_f64().unwrap_or(f64::NAN);
    ApiKeyLimits::new(as_number(per_minute), as_number(per_day))
        .map_err(|why| unreadable("the limits", why))
}

// A limit written as JavaScript writes a number: a whole one without its fraction.
fn number_of(limit: f64) -> Number {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a whole number that fits is written as one, as JavaScript writes it"
    )]
    if limit.fract() == 0.0 && limit.abs() < 9.0e15 {
        Number::from(limit as i64)
    } else {
        Number::from_f64(limit).unwrap_or_else(|| Number::from(0))
    }
}

/// Somebody known to the site by an email address.
pub type Account = AggregateRoot<AccountState>;

impl Account {
    // Every account's stream begins by giving it an address, which `register`, `bring_over` and
    // `from_stream` see to.
    const REGISTERED: &'static str = "an account's stream begins by registering it";

    // The account's own id as an event says it, since nearly every event it records is caused by
    // the account itself.
    fn own_id(&self) -> String {
        self.id().to_string()
    }

    fn key(&self, id: &ApiKeyId) -> Result<&ApiKeyOfAccount, AccountError> {
        self.state()
            .api_keys
            .iter()
            .find(|key| key.id == id.value())
            .ok_or(AccountError::NoSuchApiKey)
    }

    // Forgotten is asked before confirmed, so that a forgotten account says it is forgotten
    // whether or not it was ever confirmed.
    fn refuse_unless_in_use(&self) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if self.confirmed() {
            Ok(())
        } else {
            Err(AccountError::NotConfirmed)
        }
    }

    fn refuse_once_forgotten(&self) -> Result<(), AccountError> {
        if self.forgotten() {
            Err(AccountError::Forgotten)
        } else {
            Ok(())
        }
    }
}
