//! Somebody known to the site by an email address. Registered with nothing but the address, and
//! given a name and a password only once somebody has shown they read mail there; or brought
//! over by the import already named, confirmed and with an imported hash of their password.
//!
//! Every event it records gives the account's own id as its cause: nobody but whoever the account
//! is can register it, confirm it, sign in to it, give it a password or have it forgotten. Its
//! roles are the exception, given and taken away by somebody else, and so caused by whoever that
//! was.

mod api_key_id;
mod id;

pub use api_key_id::{ApiKeyId, ApiKeyKind};
pub use id::{AccountId, AccountKind};

use std::fmt;
use std::str::FromStr;

use super::asker::Asker;
use super::value_objects::api_key_label::ApiKeyLabel;
use super::value_objects::api_key_limits::ApiKeyLimits;
use super::value_objects::api_key_scope::ApiKeyScope;
use super::value_objects::email_address::EmailAddress;
use super::value_objects::person_name::PersonName;
use super::value_objects::role::Role;
use crate::aggregate_root::{AggregateRoot, State};
use crate::events::{
    AccountBroughtOver, AccountForgotten, AccountRegistered, ApiKeyCreated, ApiKeyLimitsChanged,
    ApiKeyRevoked, EmailAddressChangeAsked, EmailAddressChanged, EmailAddressConfirmed, Event,
    GoogleAccountLinked, NameChanged, Number, PasswordHashedAgain, PasswordSet, RoleAdded,
    RoleRemoved, SignedIn,
};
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

// The events an account applies, a part to who it is and how it is reached and a part to what it
// may do. Each passes over every event but its own, so an event is applied by one part only.
impl AccountState {
    fn apply_to_who_it_is(&mut self, event: &Event) -> Result<(), AccountError> {
        match event {
            Event::AccountRegistered(registered) => {
                let email_address = address(&registered.email_address)?;
                let at = moment(&registered.occurred_at)?;
                self.email_address = Some(email_address);
                self.registered_at = Some(at);
            }
            Event::AccountBroughtOver(brought) => {
                let email_address = address(&brought.email_address)?;
                let called = name(&brought.name)?;
                let at = moment(&brought.occurred_at)?;
                self.email_address = Some(email_address);
                self.name = Some(called);
                self.password_hash = Some(brought.password_hash.clone());
                self.password_set_at = Some(at);
                self.confirmed = true;
            }
            Event::EmailAddressConfirmed(confirmed) => {
                let called = name(&confirmed.name)?;
                let at = moment(&confirmed.occurred_at)?;
                self.name = Some(called);
                self.confirmed = true;
                // Nobody chose a password when there is none, so none was set then.
                if let Some(hash) = &confirmed.password_hash {
                    self.password_hash = Some(hash.clone());
                    self.password_set_at = Some(at);
                }
            }
            Event::EmailAddressChangeAsked(asked) => {
                let wanted = address(&asked.email_address)?;
                match self
                    .moves_asked
                    .iter_mut()
                    .find(|(reference, _)| *reference == asked.reference)
                {
                    Some(place) => place.1 = wanted,
                    None => self.moves_asked.push((asked.reference.clone(), wanted)),
                }
            }
            Event::EmailAddressChanged(changed) => {
                let email_address = address(&changed.email_address)?;
                let at = moment(&changed.occurred_at)?;
                self.email_address = Some(email_address);
                self.moved_at = Some(at);
                self.moves_asked.clear();
            }
            Event::NameChanged(changed) => self.name = Some(name(&changed.name)?),
            Event::PasswordSet(set) => {
                let at = moment(&set.occurred_at)?;
                self.password_hash = Some(set.password_hash.clone());
                self.password_set_at = Some(at);
            }
            // Nobody chose anything: it is the same password, so when it was set stays when
            // somebody last chose it.
            Event::PasswordHashedAgain(hashed) => {
                self.password_hash = Some(hashed.password_hash.clone());
            }
            Event::GoogleAccountLinked(linked) => {
                self.google_subject = Some(linked.subject.clone());
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_what_it_may_do(&mut self, event: &Event) -> Result<(), AccountError> {
        match event {
            Event::RoleAdded(added) => {
                let role = role(&added.role)?;
                if !self.roles.contains(&role) {
                    self.roles.push(role);
                }
            }
            Event::RoleRemoved(removed) => {
                let role = role(&removed.role)?;
                self.roles.retain(|held| *held != role);
            }
            // A key id is made new each time, so one made twice is not a case the account decides:
            // the later says what the key is, and it is as unrevoked as a key is when it is made.
            Event::ApiKeyCreated(created) => {
                let scope = ApiKeyScope::from_str(&created.scope)
                    .map_err(|why| unreadable("the scope", why))?;
                let limits = limits_of(&created.per_minute, &created.per_day)?;
                let made_at = moment(&created.occurred_at)?;
                let key = ApiKeyOfAccount {
                    id: created.key_id.clone(),
                    key_hash: created.key_hash.clone(),
                    label: created.label.clone(),
                    scope,
                    tournament: created.tournament.clone(),
                    limits,
                    made_at,
                    revoked: false,
                };
                match self.api_keys.iter_mut().find(|known| known.id == key.id) {
                    Some(place) => *place = key,
                    None => self.api_keys.push(key),
                }
            }
            Event::ApiKeyRevoked(revoked) => {
                if let Some(key) = self
                    .api_keys
                    .iter_mut()
                    .find(|known| known.id == revoked.key_id)
                {
                    key.revoked = true;
                }
            }
            Event::ApiKeyLimitsChanged(changed) => {
                let limits = limits_of(&changed.per_minute, &changed.per_day)?;
                if let Some(key) = self
                    .api_keys
                    .iter_mut()
                    .find(|known| known.id == changed.key_id)
                {
                    key.limits = limits;
                }
            }
            // What follows being forgotten in a stream is not asked about here: nothing is
            // appended to a forgotten account's stream, which the version it is appended at sees
            // to, so a stream is not read that does.
            Event::AccountForgotten(_) => {
                self.forgotten = true;
                // A key is a way in, and none of a forgotten account's may be left one.
                self.api_keys.clear();
                // So that whatever asks what an account may do gets the right answer without
                // also having to ask whether it is forgotten.
                self.roles.clear();
                // An address asked for is kept of the person, and a link carrying its reference
                // must find nothing once they are forgotten.
                self.moves_asked.clear();
            }
            _ => {}
        }
        Ok(())
    }
}

impl State for AccountState {
    type Event = Event;
    type Kind = AccountKind;
    type Error = AccountError;

    fn apply(&mut self, event: &Event) -> Result<(), AccountError> {
        // Read all of what an event says before any of it changes the account, so that an event
        // that cannot be applied leaves it as it was. Signing in is kept as a record that it
        // happened, and changes nothing the account decides by. Any other kind of event is another
        // thing's, and passed over.
        self.apply_to_who_it_is(event)?;
        self.apply_to_what_it_may_do(event)
    }
}

/// Somebody known to the site by an email address.
pub type Account = AggregateRoot<AccountState>;

impl Account {
    /// A new account at `email_address`, and nothing else: no name and no password, because
    /// whoever registers has not yet shown the address is theirs. `email_address_hash` is made
    /// by whatever registers it, since the key it is made with is the site's and not the
    /// domain's.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[must_use]
    pub fn register(
        id: AccountId,
        email_address: &EmailAddress,
        email_address_hash: &str,
        at: ReadOnlyDate,
    ) -> Self {
        let mut account = Self::new(id, AccountState::default());
        let by = account.id().to_string();
        account.record(Event::AccountRegistered(AccountRegistered {
            created_by: by,
            occurred_at: at.to_iso_string(),
            email_address: email_address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
        }));
        account
    }

    /// An account brought over by the import, begun as it was before: called `name`, confirmed,
    /// and with `password_hash` as it was imported, so that its owner gets in with the password
    /// they already have.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[must_use]
    pub fn bring_over(
        id: AccountId,
        name: &PersonName,
        email_address: &EmailAddress,
        email_address_hash: &str,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Self {
        let mut account = Self::new(id, AccountState::default());
        let by = account.id().to_string();
        account.record(Event::AccountBroughtOver(AccountBroughtOver {
            created_by: by,
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
            email_address: email_address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
            password_hash: password_hash.to_owned(),
        }));
        account
    }

    /// The account `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Account.Unreadable` where an event says something an account cannot be made from, and
    /// `Account.NotRegistered` where the stream did not begin by registering the account or
    /// bringing it over. A stream like either is refused whole, and not made into half of an
    /// account.
    pub fn from_stream(id: AccountId, events: &[Event]) -> Result<Self, AccountError> {
        let account = Self::rebuilt_from(id, AccountState::default(), events)?;
        if account.state().email_address.is_none() {
            return Err(AccountError::NotRegistered);
        }
        Ok(account)
    }

    // Every account's stream begins by giving it an address, which `register`, `bring_over` and
    // `from_stream` see to.
    const REGISTERED: &'static str = "an account's stream begins by registering it";

    /// Where the account is reached.
    ///
    /// # Panics
    ///
    /// Only where the account was made by none of `register`, `bring_over` and `from_stream`,
    /// which is not a way to make one: it is registered or brought over, or rebuilt from a stream
    /// that began so.
    #[must_use]
    pub fn email_address(&self) -> &EmailAddress {
        self.state().email_address.as_ref().expect(Self::REGISTERED)
    }

    /// What the account is called, or nothing until it is confirmed.
    #[must_use]
    pub fn name(&self) -> Option<&PersonName> {
        self.state().name.as_ref()
    }

    /// The hash of the password the account is signed in with, or nothing until it has one.
    /// Nothing rather than an empty string, so that whatever checks a password has to decide what
    /// an account without one means.
    #[must_use]
    pub fn password_hash(&self) -> Option<&str> {
        self.state().password_hash.as_deref()
    }

    /// When the account was registered here, or nothing for one brought over by the import,
    /// whose own beginning that site's export does not give: the moment it was brought over would
    /// make a long-standing member look new.
    #[must_use]
    pub fn registered_at(&self) -> Option<ReadOnlyDate> {
        self.state().registered_at
    }

    /// When somebody last chose the account's password, or nothing if nobody has. A link that
    /// sets a password is judged against it: one made before the password was last chosen has
    /// been spent.
    #[must_use]
    pub fn password_set_at(&self) -> Option<ReadOnlyDate> {
        self.state().password_set_at
    }

    /// When the account last moved to another address, or nothing if it never has: so that a link
    /// sent to the address it moved from, made before then, can be known to have been sent
    /// somewhere the account no longer is.
    #[must_use]
    pub fn moved_at(&self) -> Option<ReadOnlyDate> {
        self.state().moved_at
    }

    /// The keys the account has made, in the order it made them, revoked ones among them. None
    /// once it is forgotten.
    #[must_use]
    pub fn api_keys(&self) -> &[ApiKeyOfAccount] {
        &self.state().api_keys
    }

    /// Whether its email address has been shown to be somebody's.
    #[must_use]
    pub fn confirmed(&self) -> bool {
        self.state().confirmed
    }

    /// The subject of the Google account linked to it, where one is.
    #[must_use]
    pub fn google_subject(&self) -> Option<&str> {
        self.state().google_subject.as_deref()
    }

    /// Whether it has been forgotten, for good.
    #[must_use]
    pub fn forgotten(&self) -> bool {
        self.state().forgotten
    }

    /// The address moving the account to was asked for as `reference`, or nothing where no such
    /// move is waiting: never asked for, or spent by a move made since.
    #[must_use]
    pub fn move_asked_for(&self, reference: &str) -> Option<&EmailAddress> {
        self.state()
            .moves_asked
            .iter()
            .find(|(known, _)| known == reference)
            .map(|(_, address)| address)
    }

    /// Whether it holds the Administrator role.
    #[must_use]
    pub fn is_administrator(&self) -> bool {
        self.state().roles.contains(&Role::Administrator)
    }

    /// The codes of the sports whose rankings it looks after, one for each World Ranking Officer
    /// role it holds: none where it holds no such role.
    #[must_use]
    pub fn world_ranking_sports(&self) -> Vec<&'static str> {
        self.state()
            .roles
            .iter()
            .filter_map(|role| role.sport_of_world_ranking_officer())
            .collect()
    }

    /// The account as it asks for something: known to be an administrator while it holds the
    /// Administrator role, a world ranking officer, of the sports it holds the role for, while it
    /// holds one alone, since an administrator may do all a world ranking officer may, and
    /// otherwise by its id alone. A forgotten account holds no role, so asks as its id.
    #[must_use]
    pub fn asker(&self) -> Asker {
        let account = self.id().clone();
        if self.is_administrator() {
            return Asker::Administrator(account);
        }
        let sports = self.world_ranking_sports();
        if sports.is_empty() {
            Asker::Account(account)
        } else {
            Asker::WorldRankingOfficer {
                account,
                sports: sports.into_iter().map(str::to_owned).collect(),
            }
        }
    }

    /// That the address is somebody's, who is called `name` and signs in with a password hashing
    /// to `password_hash`, or with none, having shown it by signing in with Google. Only the
    /// first confirming counts: a link followed twice records one event, and a link left in an
    /// inbox cannot rename an account or change its password once it is somebody's.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn confirm(
        &mut self,
        name: &PersonName,
        password_hash: Option<&str>,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if self.confirmed() {
            return Ok(());
        }
        self.record(Event::EmailAddressConfirmed(EmailAddressConfirmed {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
            password_hash: password_hash.map(str::to_owned),
        }));
        Ok(())
    }

    /// That the account is now called `name`. The name it has already records nothing, because
    /// nothing happened. An account not yet confirmed has no name to change: it is given its first
    /// by confirming.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn change_name(&mut self, name: &PersonName, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if self.name() == Some(name) {
            return Ok(());
        }
        self.record(Event::NameChanged(NameChanged {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
        }));
        Ok(())
    }

    /// That moving the account to `address` was asked for, as `reference`, which the link sent
    /// there carries. It moves nothing. An account not yet confirmed has an address nobody has
    /// shown is theirs, and is not moved from it before they have.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn ask_to_change_email_address(
        &mut self,
        address: &EmailAddress,
        reference: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::EmailAddressChangeAsked(EmailAddressChangeAsked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            email_address: address.to_string(),
            reference: reference.to_owned(),
        }));
        Ok(())
    }

    /// That the account is now at `address`, whose keyed hash is `email_address_hash`. Every move
    /// asked for before it is spent by it. The address it has already, however it is written,
    /// records nothing, and spends nothing either: a link asked for before is as good after.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: an account is registered or brought over or rebuilt from a stream that
    /// did, and what is recorded is what an account can apply.
    pub fn change_email_address(
        &mut self,
        address: &EmailAddress,
        email_address_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if address == self.email_address() {
            return Ok(());
        }
        self.record(Event::EmailAddressChanged(EmailAddressChanged {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            email_address: address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
        }));
        Ok(())
    }

    /// That somebody signed in to the account. Whether their password was right is decided before
    /// the account is asked; what the account decides is whether it is one that can be signed in
    /// to at all.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn sign_in(&mut self, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::SignedIn(SignedIn {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// That somebody chose a new password, hashing to `password_hash`. An account not yet
    /// confirmed is refused: it has no password to replace, and giving it one would hand an
    /// account to somebody who never showed they read mail at its address.
    ///
    /// A password chosen in place of one the account had revokes every key the account has, each
    /// recorded after the password: the owner is making sure only the new password signs in, and
    /// a key made before stood behind the old one. A first password, on an account confirmed with
    /// none, replaces nothing and leaves the keys as they are.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn set_new_password(
        &mut self,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        // Asked before the password is recorded, which gives every account one.
        let replacing = self.password_hash().is_some();
        self.record(Event::PasswordSet(PasswordSet {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            password_hash: password_hash.to_owned(),
        }));
        if replacing {
            let unrevoked: Vec<String> = self
                .api_keys()
                .iter()
                .filter(|key| !key.revoked)
                .map(|key| key.id.clone())
                .collect();
            for key_id in unrevoked {
                self.record(Event::ApiKeyRevoked(ApiKeyRevoked {
                    created_by: self.own_id(),
                    occurred_at: at.to_iso_string(),
                    key_id,
                }));
            }
        }
        Ok(())
    }

    /// That the same password is now hashed a better way, as `password_hash`. Refused once the
    /// account is forgotten, since a new hash would be something new kept of the person after
    /// forgetting was to keep nothing more.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn hash_password_again(
        &mut self,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        self.record(Event::PasswordHashedAgain(PasswordHashedAgain {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            password_hash: password_hash.to_owned(),
        }));
        Ok(())
    }

    /// That the Google account Google knows as `subject` signs in to this one. Whether it should
    /// is decided before the account is asked. An account is linked to one Google account: the
    /// same one again records nothing, so a request sent twice records one event, and another is
    /// refused, so that whoever holds the account's email address for a while cannot add a way in
    /// of their own. Only an account somebody has shown is theirs is linked.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, `Account.NotConfirmed` until it is confirmed,
    /// and `Account.GoogleAccountAlreadyLinked` where another Google account is linked.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn link_google_account(
        &mut self,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        match self.state().google_subject.as_deref() {
            Some(linked) if linked == subject => return Ok(()),
            Some(_) => return Err(AccountError::GoogleAccountAlreadyLinked),
            None => {}
        }
        self.record(Event::GoogleAccountLinked(GoogleAccountLinked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            subject: subject.to_owned(),
        }));
        Ok(())
    }

    /// That `by` gave the account `role`. Only an account somebody has shown is theirs is given
    /// one, since a role given to any other would be given to whoever turns out to own the
    /// address. Whether `by` may give it is not the account's to know. A role already held is not
    /// given again, so a request sent twice records one event.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn add_role(
        &mut self,
        role: Role,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if self.state().roles.contains(&role) {
            return Ok(());
        }
        self.record(Event::RoleAdded(RoleAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            role: role.written().to_owned(),
        }));
        Ok(())
    }

    /// That `by` took `role` away from the account. One it does not hold is not taken away, and
    /// not refused either: there is nothing to lose, and a request sent twice records one event.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn remove_role(
        &mut self,
        role: Role,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if !self.state().roles.contains(&role) {
            return Ok(());
        }
        self.record(Event::RoleRemoved(RoleRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            role: role.written().to_owned(),
        }));
        Ok(())
    }

    /// That the account made the key `id`, whose hash is `key_hash`, which the account's maker
    /// alone has seen. Only an account somebody has shown is theirs makes one, since a key is a
    /// way in and one made for any other would be a way in for whoever turns out to own the
    /// address.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
    pub fn create_api_key(
        &mut self,
        id: &ApiKeyId,
        key_hash: &str,
        label: &ApiKeyLabel,
        scope: ApiKeyScope,
        tournament: Option<&str>,
        limits: &ApiKeyLimits,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::ApiKeyCreated(ApiKeyCreated {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
            key_hash: key_hash.to_owned(),
            label: label.to_string(),
            scope: scope.code().to_owned(),
            tournament: tournament.map(str::to_owned),
            per_minute: number_of(limits.per_minute()),
            per_day: number_of(limits.per_day()),
        }));
        Ok(())
    }

    /// That the account revoked its key `id`. One already revoked records nothing, so a request
    /// sent twice records one event. A key the account never made is refused as not found, the
    /// same whoever made it.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NoSuchApiKey` where it made no such
    /// key.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn revoke_api_key(&mut self, id: &ApiKeyId, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        let key = self.key(id)?;
        if key.revoked {
            return Ok(());
        }
        self.record(Event::ApiKeyRevoked(ApiKeyRevoked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
        }));
        Ok(())
    }

    /// That `by`, an administrator, changed what its key `id` may do to `limits`. The limits it
    /// has already record nothing. Whether `by` may is not the account's to know.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NoSuchApiKey` where it made no such
    /// key.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn change_api_key_limits(
        &mut self,
        id: &ApiKeyId,
        limits: &ApiKeyLimits,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if self.key(id)?.limits == *limits {
            return Ok(());
        }
        self.record(Event::ApiKeyLimitsChanged(ApiKeyLimitsChanged {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
            per_minute: number_of(limits.per_minute()),
            per_day: number_of(limits.per_day()),
        }));
        Ok(())
    }

    /// That the account is forgotten, for good. Only the first forgetting is recorded, so that
    /// whatever acts on it acts once.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn forget(&mut self, at: ReadOnlyDate) {
        if self.forgotten() {
            return;
        }
        self.record(Event::AccountForgotten(AccountForgotten {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
        }));
    }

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
