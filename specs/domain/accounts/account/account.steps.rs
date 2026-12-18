//! The steps of the account's features, one for each thing it can be asked: register, bring over,
//! confirm and the rest, carried out against `src/crates/domain/src/accounts/account.rs`. They are
//! together in one file since what they share, who asks, the stream the account is rebuilt from and
//! what it is, is said in more than one of them, and a step is defined once. Not a harness of
//! cargo's: cucumber reads the features and calls these, and there are no tests besides (`AI.md`
//! section 1).
#[path = "../../support/aggregate_features.rs"]
mod aggregate_features;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use croquetscores_domain::accounts::account::{
    Account, AccountError, AccountId, ApiKeyId, ApiKeyOfAccount,
};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::{
    AccountBroughtOver, AccountForgotten, AccountRegistered, ApiKeyCreated, ApiKeyLimitsChanged,
    ApiKeyRevoked, EmailAddressChangeAsked, EmailAddressChanged, EmailAddressConfirmed, Event,
    GoogleAccountLinked, NameChanged, Number, PasswordHashedAgain, PasswordSet, RoleAdded,
    RoleRemoved,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

/// What a scenario that does not say is confirmed as, confirmed with and brought over with: what
/// was typed is not what that scenario is about.
const A_NAME: &str = "Sam Someone";
/// The id the one key a scenario about keys makes is given, so that steps can name it.
const A_KEY_ID: &str = "api-key/7c9e6679-7425-40de-944b-e07fc1f90ae7";
const A_KEY_HASH: &str = "the-hash-of-a-key";
/// The id of a second key, for a scenario about every key an account has.
const A_SECOND_KEY_ID: &str = "api-key/0f8b2c4d-3e6a-4b7c-9d1e-2a3b4c5d6e7f";
const A_SECOND_KEY_HASH: &str = "the-hash-of-a-second-key";
const AN_IMPORTED_HASH: &str = "$old-site$stand-in";
/// Somebody other than the account, for a scenario that does not say who asked because who did is
/// not what it is about.
const SOMEBODY_ELSE: &str = "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b";
const THE_ADMINISTRATOR: &str = "account/9b2f1c4e-6d3a-4e8b-a1c7-5f0e2d4b6a80";

// An account is only ever given a hash, so what matters of this one is that it is not the
// password; how it was made does not.
/// A stand-in for the hash of `password`.
fn hash_of(password: &str) -> String {
    let mut hasher = DefaultHasher::new();
    password.hash(&mut hasher);
    format!("stand-in${:016x}", hasher.finish())
}

// Written out as hashes rather than made from a password: nothing here is a password, and
// hashing a literal makes code scanning read it as a hard-coded one.
/// The hash a scenario that does not say confirms the account's email address with.
const A_PASSWORD_HASH: &str = "stand-in$the-first-hash";
/// The hash the account's password is hashed again as.
const A_BETTER_HASH: &str = "stand-in$the-better-hash";
/// The hash of the new password set on the account.
const A_NEW_PASSWORD_HASH: &str = "stand-in$the-later-hash";

/// The scenario's hash of an email address, a stand-in since the account only carries it.
fn address_hash_of(address: &str) -> String {
    format!("stand-in${}", address.to_lowercase())
}

/// A role as a feature names it, and as the account knows it.
///
/// # Panics
///
/// Where no role is called `name`.
fn role_named(name: &str) -> Role {
    match name {
        "Administrator" => Role::Administrator,
        "AC World Ranking Officer" => Role::AcWorldRankingOfficer,
        "GC World Ranking Officer" => Role::GcWorldRankingOfficer,
        other => panic!("there is no role called {other}"),
    }
}

/// The account id written as `written`.
///
/// # Panics
///
/// Where `written` cannot be read as an account id.
fn id_of(written: &str) -> AccountId {
    AccountId::from_str(written).expect("an account id")
}

/// The moment `count` milliseconds after the start of 1970.
///
/// # Panics
///
/// Where that is further from 1970 than a moment can be.
fn moment(count: i64) -> ReadOnlyDate {
    ReadOnlyDate::from_millis(count).expect("a moment")
}

/// The account the scenario is about, the stream it is rebuilt from, and what the scenario says
/// beside it.
#[derive(Debug, Default, World)]
struct Accounts {
    id: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    /// Who asks, where somebody other than the account does: giving it a role, or taking one
    /// away.
    asked_by: Option<Asker>,
    // What a step says beside what it is about, for the step that is about it.
    name: Option<String>,
    email_address_hash: Option<String>,
    password_hash: Option<String>,
    reference: Option<String>,
    per_minute: Option<f64>,
    per_day: Option<f64>,
    // The stream an account is rebuilt from, and the account.
    stream: Vec<Event>,
    account: Option<Account>,
    /// What refused the last step that could be refused, where it was refused. A step that cannot
    /// be refused, such as registering, leaves it as it was, since no scenario asks whether one was.
    refusal: Option<String>,
}

impl Accounts {
    /// The id of the account the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account.
    fn id(&self) -> &AccountId {
        self.id.as_ref().expect("no account was named")
    }

    /// The account's own id, written out, as what it records says who caused it.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account.
    fn own_id(&self) -> String {
        self.id().to_string()
    }

    /// The moment the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario named no moment.
    fn now(&self) -> ReadOnlyDate {
        self.moment.expect("no moment was named")
    }

    /// The account the scenario made or rebuilt.
    ///
    /// # Panics
    ///
    /// Where the scenario has no account.
    fn account(&self) -> &Account {
        self.account
            .as_ref()
            .unwrap_or_else(|| panic!("there is no account: {:?}", self.refusal))
    }

    /// Whoever asks, or somebody other than the account where the scenario does not say.
    fn asker(&self) -> AccountId {
        self.asked_by
            .as_ref()
            .map_or_else(|| id_of(SOMEBODY_ELSE), |asker| asker.account().clone())
    }

    /// The hash of `address`: the one the scenario gave, or else a stand-in.
    fn address_hash(&self, address: &str) -> String {
        self.email_address_hash
            .clone()
            .unwrap_or_else(|| address_hash_of(address))
    }

    fn push(&mut self, event: Event) {
        self.stream.push(event);
    }

    // Asking an account something may be refused, and the scenario says whether it expects that,
    // so a refusal is kept rather than raised, and forgotten when a later asking succeeds.
    /// Asks the account what `asking` asks it, and keeps the refusal where it is refused.
    ///
    /// # Panics
    ///
    /// Where there is no account to ask, or `asking` panics.
    fn ask(&mut self, asking: impl FnOnce(&mut Account, &Accounts) -> Result<(), AccountError>) {
        let mut account = self.account.take().expect("there is no account");
        let result = asking(&mut account, self);
        self.account = Some(account);
        self.refusal = result.err().map(|refusal| refusal.code().to_owned());
    }

    /// The first thing the account recorded.
    ///
    /// # Panics
    ///
    /// Where the scenario has no account, or it recorded nothing.
    fn first_recorded(&self) -> &Event {
        self.account()
            .recorded()
            .first()
            .expect("it recorded nothing")
    }

    /// The key the scenario made, as the account holds it.
    ///
    /// # Panics
    ///
    /// Where the scenario has no account, or it holds no key made as the one the scenario makes.
    fn key(&self) -> &ApiKeyOfAccount {
        self.account()
            .api_keys()
            .iter()
            .find(|key| key.id == A_KEY_ID)
            .expect("the account has no such key")
    }
}

/// The email address written as `written`.
///
/// # Panics
///
/// Where the domain refuses `written` as an email address.
fn address(written: &str) -> EmailAddress {
    EmailAddress::new(written).expect("an email address")
}

/// The person's name written as `written`.
///
/// # Panics
///
/// Where the domain refuses `written` as a person's name.
fn name(written: &str) -> PersonName {
    PersonName::new(written).expect("a name")
}

// Who asks ---------------------------------------------------------------------------------

/// Says that the account `account` asks.
///
/// # Panics
///
/// Where `account` cannot be read as an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Accounts, account: String) {
    world.asked_by = Some(Asker::Account(id_of(&account)));
}

/// Says that the account `account`, a world ranking officer for `sport`, asks.
///
/// # Panics
///
/// Where `account` cannot be read as an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}, who is a world ranking officer for {string}")]
fn it_is_asked_for_by_an_officer(world: &mut Accounts, account: String, sport: String) {
    world.asked_by = Some(Asker::WorldRankingOfficer {
        account: id_of(&account),
        sports: vec![sport],
    });
}

/// Says that the account `account`, who administers the site, asks.
///
/// # Panics
///
/// Where `account` cannot be read as an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}, who administers the site")]
fn it_is_asked_for_by_an_administrator(world: &mut Accounts, account: String) {
    world.asked_by = Some(Asker::Administrator(id_of(&account)));
}

// What a step says beside what it is about ------------------------------------------------------

/// Names the account written as `written`.
///
/// # Panics
///
/// Where `written` cannot be read as an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Accounts, written: String) {
    world.id = Some(id_of(&written));
}

/// Names the moment `count` milliseconds after the start of 1970.
///
/// # Panics
///
/// As `moment` does: where that is further from 1970 than a moment can be.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Accounts, count: i64) {
    world.moment = Some(moment(count));
}

#[given(expr = "the name {string}")]
fn the_name(world: &mut Accounts, written: String) {
    world.name = Some(written);
}

#[given(expr = "the email address hash {string}")]
fn the_email_address_hash(world: &mut Accounts, written: String) {
    world.email_address_hash = Some(written);
}

#[given(expr = "the password hash {string}")]
fn the_password_hash(world: &mut Accounts, written: String) {
    world.password_hash = Some(written);
}

#[given(expr = "the reference {string}")]
fn the_reference(world: &mut Accounts, written: String) {
    world.reference = Some(written);
}

#[given(expr = "the key is to be allowed {int} requests a minute")]
fn the_key_is_to_be_allowed_a_minute(world: &mut Accounts, count: f64) {
    world.per_minute = Some(count);
}

#[given(expr = "the key is to be allowed {int} requests a day")]
fn the_key_is_to_be_allowed_a_day(world: &mut Accounts, count: f64) {
    world.per_day = Some(count);
}

// The stream ----------------------------------------------------------------------------------

/// The account being registered at `written`, as the stream keeps it.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
fn registered(world: &Accounts, written: &str) -> Event {
    Event::AccountRegistered(AccountRegistered {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        email_address: written.to_owned(),
        email_address_hash: world.address_hash(written),
    })
}

/// Keeps the account being registered at `written` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where an account was registered at {string}")]
fn a_stream_where_an_account_was_registered(world: &mut Accounts, written: String) {
    let event = registered(world, &written);
    world.push(event);
}

/// Keeps the account being brought over at `written` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment, or no name was given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where an account was brought over at {string}")]
fn a_stream_where_an_account_was_brought_over(world: &mut Accounts, written: String) {
    let event = Event::AccountBroughtOver(AccountBroughtOver {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        name: world.name.clone().expect("no name was given"),
        email_address: written.clone(),
        email_address_hash: world.address_hash(&written),
        password_hash: world
            .password_hash
            .clone()
            .unwrap_or_else(|| AN_IMPORTED_HASH.to_owned()),
    });
    world.push(event);
}

/// The account's email address being confirmed as `name`, with `password_hash`, as the stream keeps
/// it.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
fn confirmed(world: &Accounts, name: &str, password_hash: Option<String>) -> Event {
    Event::EmailAddressConfirmed(EmailAddressConfirmed {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        name: name.to_owned(),
        password_hash,
    })
}

/// Keeps the account's email address being confirmed as `written` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its email address was confirmed as {string}")]
fn its_email_address_was_confirmed_as(world: &mut Accounts, written: String) {
    let event = confirmed(world, &written, Some(A_PASSWORD_HASH.to_owned()));
    world.push(event);
}

/// Keeps the account's email address being confirmed with the password hash `hash` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "its email address was confirmed with the password hash {string}")]
fn its_email_address_was_confirmed_with_the_password_hash(world: &mut Accounts, hash: String) {
    let event = confirmed(world, A_NAME, Some(hash));
    world.push(event);
}

/// Keeps the account's email address being confirmed with no password in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given("its email address was confirmed with no password")]
fn its_email_address_was_confirmed_with_no_password(world: &mut Accounts) {
    let event = confirmed(world, A_NAME, None);
    world.push(event);
}

/// Keeps the account's name being changed to `written` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "its name was changed to {string}")]
fn its_name_was_changed_to(world: &mut Accounts, written: String) {
    let event = Event::NameChanged(NameChanged {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        name: written,
    });
    world.push(event);
}

/// Keeps a move of the account to `written` being asked for in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment, or no reference was given.
#[given(expr = "moving it to {string} was asked for")]
fn moving_it_was_asked_for(world: &mut Accounts, written: String) {
    let event = Event::EmailAddressChangeAsked(EmailAddressChangeAsked {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        email_address: written,
        reference: world.reference.clone().expect("no reference was given"),
    });
    world.push(event);
}

/// Keeps the account being moved to `written` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "it was moved to {string}")]
fn it_was_moved_to(world: &mut Accounts, written: String) {
    let event = Event::EmailAddressChanged(EmailAddressChanged {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        email_address_hash: address_hash_of(&written),
        email_address: written,
    });
    world.push(event);
}

/// Keeps the account's password being hashed again in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given("its password was hashed again")]
fn its_password_was_hashed_again(world: &mut Accounts) {
    let event = Event::PasswordHashedAgain(PasswordHashedAgain {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        password_hash: A_BETTER_HASH.to_owned(),
    });
    world.push(event);
}

/// Keeps a new password being set on the account in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given("a new password was set on the account")]
fn a_new_password_was_set_on_the_account(world: &mut Accounts) {
    let event = Event::PasswordSet(PasswordSet {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        password_hash: A_NEW_PASSWORD_HASH.to_owned(),
    });
    world.push(event);
}

/// Keeps the role `role` being added to the account in the stream, by whoever asks.
///
/// # Panics
///
/// Where the scenario named no moment, or no role is called `role`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the role {string} was added to it")]
fn the_role_was_added_to_it(world: &mut Accounts, role: String) {
    let event = Event::RoleAdded(RoleAdded {
        created_by: world.asker().to_string(),
        occurred_at: world.now().to_iso_string(),
        role: role_named(&role).written().to_owned(),
    });
    world.push(event);
}

/// Keeps the role `role` being removed from the account in the stream, by whoever asks.
///
/// # Panics
///
/// Where the scenario named no moment, or no role is called `role`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the role {string} was removed from it")]
fn the_role_was_removed_from_it(world: &mut Accounts, role: String) {
    let event = Event::RoleRemoved(RoleRemoved {
        created_by: world.asker().to_string(),
        occurred_at: world.now().to_iso_string(),
        role: role_named(&role).written().to_owned(),
    });
    world.push(event);
}

/// Keeps the Google account `subject` being linked to the account in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "the Google account {string} was linked to it")]
fn the_google_account_was_linked_to_it(world: &mut Accounts, subject: String) {
    let event = Event::GoogleAccountLinked(GoogleAccountLinked {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        subject,
    });
    world.push(event);
}

/// Keeps the account being forgotten in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given("it was forgotten")]
#[given("a stream that begins with the account being forgotten")]
fn it_was_forgotten(world: &mut Accounts) {
    let event = Event::AccountForgotten(AccountForgotten {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
    });
    world.push(event);
}

/// Keeps the account making a key labelled `label` in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "a key labelled {string} was made")]
fn a_key_labelled_was_made(world: &mut Accounts, label: String) {
    let event = Event::ApiKeyCreated(ApiKeyCreated {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        key_id: A_KEY_ID.to_owned(),
        key_hash: A_KEY_HASH.to_owned(),
        label,
        scope: "read-and-write".to_owned(),
        tournament: None,
        per_minute: Number::from(60),
        per_day: Number::from(10_000),
    });
    world.push(event);
}

/// Keeps the account making a second key labelled `label` in the stream, beside the one `a key
/// labelled` makes.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given(expr = "a second key labelled {string} was made")]
fn a_second_key_labelled_was_made(world: &mut Accounts, label: String) {
    let event = Event::ApiKeyCreated(ApiKeyCreated {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        key_id: A_SECOND_KEY_ID.to_owned(),
        key_hash: A_SECOND_KEY_HASH.to_owned(),
        label,
        scope: "read-and-write".to_owned(),
        tournament: None,
        per_minute: Number::from(60),
        per_day: Number::from(10_000),
    });
    world.push(event);
}

/// Keeps the account revoking the key in the stream.
///
/// # Panics
///
/// Where the scenario named no account, or no moment.
#[given("the key was revoked")]
fn the_key_was_revoked(world: &mut Accounts) {
    let event = Event::ApiKeyRevoked(ApiKeyRevoked {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        key_id: A_KEY_ID.to_owned(),
    });
    world.push(event);
}

/// Keeps the limits of the key being changed in the stream, to the limits the scenario gave.
///
/// # Panics
///
/// Where the scenario named no moment, or gave no limit a minute or no limit a day.
#[given("the limits of the key were changed")]
fn the_limits_of_the_key_were_changed(world: &mut Accounts) {
    let event = Event::ApiKeyLimitsChanged(ApiKeyLimitsChanged {
        created_by: THE_ADMINISTRATOR.to_owned(),
        occurred_at: world.now().to_iso_string(),
        key_id: A_KEY_ID.to_owned(),
        per_minute: number_of(world.per_minute.expect("no limit a minute was given")),
        per_day: number_of(world.per_day.expect("no limit a day was given")),
    });
    world.push(event);
}

/// A limit the scenario gave, as an event writes it.
fn number_of(count: f64) -> Number {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a limit a scenario gives is read by `{int}`, so is a whole number an i64 holds"
    )]
    Number::from(count as i64)
}

// What was kept, written over after the fact, so that a stream is one the site would have
// refused to keep. Said of the last thing kept, which is what the scenario has just made.
/// The last thing kept in the stream.
///
/// # Panics
///
/// Where nothing has been kept.
fn last_kept(world: &mut Accounts) -> &mut Event {
    world.stream.last_mut().expect("nothing has been kept")
}

/// Writes the email address `written` over the last thing kept.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept has no email address.
#[given(expr = "the last thing kept has the email address {string}")]
fn the_last_thing_kept_has_the_email_address(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::AccountRegistered(kept) => kept.email_address = written,
        Event::AccountBroughtOver(kept) => kept.email_address = written,
        Event::EmailAddressChanged(kept) => kept.email_address = written,
        Event::EmailAddressChangeAsked(kept) => kept.email_address = written,
        other => panic!("it has no email address: {other:?}"),
    }
}

/// Writes the moment `written` over the last thing kept.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept has no moment this step changes.
#[given(expr = "the last thing kept has the moment {string}")]
fn the_last_thing_kept_has_the_moment(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::AccountRegistered(kept) => kept.occurred_at = written,
        Event::AccountBroughtOver(kept) => kept.occurred_at = written,
        Event::EmailAddressConfirmed(kept) => kept.occurred_at = written,
        Event::PasswordSet(kept) => kept.occurred_at = written,
        other => panic!("it has no moment to change: {other:?}"),
    }
}

/// Writes the name `written` over the last thing kept.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept has no name.
#[given(expr = "the last thing kept has the name {string}")]
fn the_last_thing_kept_has_the_name(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::EmailAddressConfirmed(kept) => kept.name = written,
        Event::AccountBroughtOver(kept) => kept.name = written,
        Event::NameChanged(kept) => kept.name = written,
        other => panic!("it has no name: {other:?}"),
    }
}

/// Writes the scope `written` over the last thing kept.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a key being made.
#[given(expr = "the last thing kept has the scope {string}")]
fn the_last_thing_kept_has_the_scope(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::ApiKeyCreated(kept) => kept.scope = written,
        other => panic!("it has no scope: {other:?}"),
    }
}

/// Writes `count` requests a minute over the last thing kept.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept has no limits.
#[given(expr = "the last thing kept has {int} requests a minute")]
fn the_last_thing_kept_has_requests_a_minute(world: &mut Accounts, count: i64) {
    match last_kept(world) {
        Event::ApiKeyCreated(kept) => kept.per_minute = Number::from(count),
        Event::ApiKeyLimitsChanged(kept) => kept.per_minute = Number::from(count),
        other => panic!("it has no limits: {other:?}"),
    }
}

// Rebuilding ------------------------------------------------------------------------------------

/// Rebuilds the account from the stream, and keeps the refusal where it is refused.
///
/// What refused an earlier attempt is forgotten when this one succeeds, so that a step that asks
/// whether the last attempt was refused is not answered by one before it.
///
/// # Panics
///
/// Where the scenario named no account.
#[given("the account is rebuilt from the stream")]
#[when("the account is rebuilt from the stream")]
fn the_account_is_rebuilt_from_the_stream(world: &mut Accounts) {
    match Account::from_stream(world.id().clone(), &world.stream) {
        Ok(account) => {
            world.account = Some(account);
            world.refusal = None;
        }
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

// What is asked ---------------------------------------------------------------------------------

/// Registers the account at `written`.
///
/// # Panics
///
/// Where the scenario named no account, or no moment, or the domain refuses `written` as an email
/// address, or the domain panics on registering it, which `Account::register` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "an account is registered at {string}")]
fn an_account_is_registered_at(world: &mut Accounts, written: String) {
    let hash = world.address_hash(&written);
    world.account = Some(Account::register(
        world.id().clone(),
        &address(&written),
        &hash,
        world.now(),
    ));
}

/// Brings the account over at `written`.
///
/// # Panics
///
/// Where the scenario named no account, or no moment, or no name was given, or the domain refuses
/// the name or `written` as an email address, or the domain panics on bringing it over, which
/// `Account::bring_over` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "an account is brought over at {string}")]
fn an_account_is_brought_over_at(world: &mut Accounts, written: String) {
    let hash = world.address_hash(&written);
    let password_hash = world
        .password_hash
        .clone()
        .unwrap_or_else(|| AN_IMPORTED_HASH.to_owned());
    let called = name(world.name.as_deref().expect("no name was given"));
    world.account = Some(Account::bring_over(
        world.id().clone(),
        &called,
        &address(&written),
        &hash,
        &password_hash,
        world.now(),
    ));
}

/// Confirms the account's email address as `called`, with `password_hash`.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to confirm, or the domain refuses
/// `called` as a person's name, or the domain panics on confirming it, which `Account::confirm`
/// says never happens in practice.
fn confirm(world: &mut Accounts, called: &str, password_hash: Option<&str>) {
    let at = world.now();
    world.ask(|account, _| account.confirm(&name(called), password_hash, at));
}

/// Confirms the account's email address as `called`.
///
/// # Panics
///
/// As `confirm` does: where the scenario named no moment, or there is no account to confirm, or the
/// domain refuses `called` as a person's name, or panics on confirming it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account's email address is confirmed as {string}")]
fn the_accounts_email_address_is_confirmed_as(world: &mut Accounts, called: String) {
    confirm(world, &called, Some(A_PASSWORD_HASH));
}

/// Confirms the account's email address with the password hash `hash`.
///
/// # Panics
///
/// As `confirm` does: where the scenario named no moment, or there is no account to confirm, or the
/// domain panics on confirming it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account's email address is confirmed with the password hash {string}")]
fn the_accounts_email_address_is_confirmed_with_the_password_hash(
    world: &mut Accounts,
    hash: String,
) {
    confirm(world, A_NAME, Some(&hash));
}

/// Confirms the account's email address with no password.
///
/// # Panics
///
/// As `confirm` does: where the scenario named no moment, or there is no account to confirm, or the
/// domain panics on confirming it.
#[when("the account's email address is confirmed with no password")]
fn the_accounts_email_address_is_confirmed_with_no_password(world: &mut Accounts) {
    confirm(world, A_NAME, None);
}

/// Confirms the account's email address with a hash of the password `password`.
///
/// # Panics
///
/// As `confirm` does: where the scenario named no moment, or there is no account to confirm, or the
/// domain panics on confirming it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account's email address is confirmed with the password {string}")]
fn the_accounts_email_address_is_confirmed_with_the_password(
    world: &mut Accounts,
    password: String,
) {
    confirm(world, A_NAME, Some(&hash_of(&password)));
}

/// Changes the account's name to `called`.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain refuses
/// `called` as a person's name, or the domain panics on changing it, which `Account::change_name`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account's name is changed to {string}")]
fn the_accounts_name_is_changed_to(world: &mut Accounts, called: String) {
    let at = world.now();
    world.ask(|account, _| account.change_name(&name(&called), at));
}

/// Asks for the account to be moved to `written`, as the reference the scenario gave.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or no reference was given, or
/// the domain refuses `written` as an email address, or the domain panics on asking it, which
/// `Account::ask_to_change_email_address` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "moving the account to {string} is asked for")]
fn moving_the_account_is_asked_for(world: &mut Accounts, written: String) {
    let at = world.now();
    world.ask(|account, world| {
        let reference = world.reference.as_deref().expect("no reference was given");
        account.ask_to_change_email_address(&address(&written), reference, at)
    });
}

/// Moves the account to `written`.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain refuses
/// `written` as an email address, or the domain panics on moving it, which
/// `Account::change_email_address` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account is moved to {string}")]
fn the_account_is_moved_to(world: &mut Accounts, written: String) {
    let at = world.now();
    world.ask(|account, world| {
        let hash = world.address_hash(&written);
        account.change_email_address(&address(&written), &hash, at)
    });
}

/// Signs in to the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// signing in, which `Account::sign_in` says never happens in practice.
#[when("the account is signed in to")]
fn the_account_is_signed_in_to(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.sign_in(at));
}

/// Sets a new password on the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// setting it, which `Account::set_new_password` says never happens in practice.
#[when("a new password is set on the account")]
fn a_new_password_is_set_on_the_account(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.set_new_password(A_NEW_PASSWORD_HASH, at));
}

/// Sets a hash of the password `password` on the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// setting it, which `Account::set_new_password` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the new password {string} is set on the account")]
fn the_new_password_is_set_on_the_account(world: &mut Accounts, password: String) {
    let at = world.now();
    world.ask(|account, _| account.set_new_password(&hash_of(&password), at));
}

/// Hashes the account's password again.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// hashing it, which `Account::hash_password_again` says never happens in practice.
#[when("its password is hashed again")]
fn its_password_is_hashed_again(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.hash_password_again(A_BETTER_HASH, at));
}

/// Hashes the account's password `password` again.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// hashing it, which `Account::hash_password_again` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "its password {string} is hashed again")]
fn its_password_is_hashed_again_as(world: &mut Accounts, password: String) {
    let at = world.now();
    world.ask(|account, _| account.hash_password_again(&hash_of(&password), at));
}

/// Links the Google account `subject` to the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// linking it, which `Account::link_google_account` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the Google account {string} is linked to the account")]
fn the_google_account_is_linked_to_the_account(world: &mut Accounts, subject: String) {
    let at = world.now();
    world.ask(|account, _| account.link_google_account(&subject, at));
}

/// Adds the role `role` to the account, as whoever asks.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or no role is called `role`,
/// or the domain panics on adding it, which `Account::add_role` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the role {string} is added to the account")]
fn the_role_is_added_to_the_account(world: &mut Accounts, role: String) {
    let (at, by) = (world.now(), world.asker());
    world.ask(|account, _| account.add_role(role_named(&role), &by, at));
}

/// Removes the role `role` from the account, as whoever asks.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or no role is called `role`,
/// or the domain panics on removing it, which `Account::remove_role` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the role {string} is removed from the account")]
fn the_role_is_removed_from_the_account(world: &mut Accounts, role: String) {
    let (at, by) = (world.now(), world.asker());
    world.ask(|account, _| account.remove_role(role_named(&role), &by, at));
}

/// Makes a key labelled `label` on the account, with the usual limits.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain refuses `label`
/// as a key's label, or the domain panics on making it, which `Account::create_api_key` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account makes a key labelled {string}")]
fn the_account_makes_a_key_labelled(world: &mut Accounts, label: String) {
    let at = world.now();
    world.ask(|account, _| {
        account.create_api_key(
            &ApiKeyId::from_str(A_KEY_ID).expect("a key id"),
            A_KEY_HASH,
            &ApiKeyLabel::new(&label).expect("a label"),
            ApiKeyScope::from_str("read-and-write").expect("a scope"),
            None,
            &ApiKeyLimits::usual(),
            at,
        )
    });
}

/// Revokes the key on the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// revoking it, which `Account::revoke_api_key` says never happens in practice.
#[when("the account revokes the key")]
fn the_account_revokes_the_key(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| {
        account.revoke_api_key(&ApiKeyId::from_str(A_KEY_ID).expect("a key id"), at)
    });
}

/// Changes the limits of the key on the account to the limits the scenario gave, as the
/// administrator.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or no limit a minute or no
/// limit a day was given, or the domain refuses them as limits, or the domain panics on changing
/// them, which `Account::change_api_key_limits` says never happens in practice.
#[when("the limits of the key are changed")]
fn the_limits_of_the_key_are_changed(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, world| {
        let limits = ApiKeyLimits::new(
            world.per_minute.expect("no limit a minute was given"),
            world.per_day.expect("no limit a day was given"),
        )
        .expect("limits");
        account.change_api_key_limits(
            &ApiKeyId::from_str(A_KEY_ID).expect("a key id"),
            &limits,
            &id_of(THE_ADMINISTRATOR),
            at,
        )
    });
}

/// Forgets the account.
///
/// # Panics
///
/// Where the scenario named no moment, or there is no account to ask, or the domain panics on
/// forgetting it, which `Account::forget` says never happens in practice.
#[when("the account is forgotten")]
fn the_account_is_forgotten(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| {
        account.forget(at);
        Ok(())
    });
}

// What it recorded --------------------------------------------------------------------------------

/// Checks that the account recorded `count` events.
///
/// # Panics
///
/// Where the scenario has no account, or it recorded another number.
#[then(expr = "it has recorded {int} event")]
#[then(expr = "it has recorded {int} events")]
fn it_has_recorded_events(world: &mut Accounts, count: usize) {
    assert_eq!(world.account().recorded().len(), count);
}

/// Checks that the first thing the account recorded is what `is_it` looks for.
///
/// # Panics
///
/// Where the scenario has no account, or it recorded nothing, or the first thing it recorded is
/// something else.
fn first_is(world: &Accounts, is_it: impl Fn(&Event) -> bool) {
    let first = world.first_recorded();
    assert!(is_it(first), "it recorded {first:?}");
}

/// Checks that the first thing the account recorded is its registering.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its registering")]
fn first_is_registering(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountRegistered(_)));
}

/// Checks that the first thing the account recorded is its being brought over.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its being brought over")]
fn first_is_being_brought_over(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountBroughtOver(_)));
}

/// Checks that the first thing the account recorded is its email address being confirmed.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its email address being confirmed")]
fn first_is_being_confirmed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressConfirmed(_))
    });
}

/// Checks that the first thing the account recorded is its name being changed.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its name being changed")]
fn first_is_name_being_changed(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::NameChanged(_)));
}

/// Checks that the first thing the account recorded is a move being asked for.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is a move being asked for")]
fn first_is_a_move_being_asked_for(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressChangeAsked(_))
    });
}

/// Checks that the first thing the account recorded is its email address being changed.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its email address being changed")]
fn first_is_email_address_being_changed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressChanged(_))
    });
}

/// Checks that the first thing the account recorded is its signing in.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its signing in")]
fn first_is_signing_in(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::SignedIn(_)));
}

/// Checks that the first thing the account recorded is its password being set.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its password being set")]
fn first_is_password_being_set(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::PasswordSet(_)));
}

/// Checks that the first thing the account recorded is its password being hashed again.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its password being hashed again")]
fn first_is_password_being_hashed_again(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::PasswordHashedAgain(_))
    });
}

/// Checks that the first thing the account recorded is a Google account being linked.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is a Google account being linked")]
fn first_is_a_google_account_being_linked(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::GoogleAccountLinked(_))
    });
}

/// Checks that the first thing the account recorded is its being given a role.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its being given a role")]
fn first_is_being_given_a_role(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::RoleAdded(_)));
}

/// Checks that the first thing the account recorded is its losing a role.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its losing a role")]
fn first_is_losing_a_role(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::RoleRemoved(_)));
}

/// Checks that the first thing the account recorded is a key being made.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is a key being made")]
fn first_is_a_key_being_made(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::ApiKeyCreated(_)));
}

/// Checks that the first thing the account recorded is a key being revoked.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is a key being revoked")]
fn first_is_a_key_being_revoked(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::ApiKeyRevoked(_)));
}

/// Checks that the first thing the account recorded is the limits of a key being changed.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is the limits of a key being changed")]
fn first_is_the_limits_being_changed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::ApiKeyLimitsChanged(_))
    });
}

/// Checks that the first thing the account recorded is its being forgotten.
///
/// # Panics
///
/// As `first_is` does: where there is no account, or it recorded nothing, or the first thing it
/// recorded is something else.
#[then("the first thing it recorded is its being forgotten")]
fn first_is_being_forgotten(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountForgotten(_)));
}

/// Checks that the account's recording its registering says the email address hash `hash`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its registering, or it
/// says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its registering says the email address hash {string}")]
fn its_registering_says_the_email_address_hash(world: &mut Accounts, hash: String) {
    let Event::AccountRegistered(registered) = world.first_recorded() else {
        panic!("it did not record its registering");
    };
    assert_eq!(registered.email_address_hash, hash);
}

/// Checks that the account's recording its being brought over says the email address hash `hash`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its being brought over,
/// or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its being brought over says the email address hash {string}")]
fn its_being_brought_over_says_the_email_address_hash(world: &mut Accounts, hash: String) {
    let Event::AccountBroughtOver(brought) = world.first_recorded() else {
        panic!("it did not record its being brought over");
    };
    assert_eq!(brought.email_address_hash, hash);
}

/// Checks that the account's recording its name being changed says the name `called`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its name being changed,
/// or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its name being changed says the name {string}")]
fn its_name_being_changed_says_the_name(world: &mut Accounts, called: String) {
    let Event::NameChanged(changed) = world.first_recorded() else {
        panic!("it did not record its name being changed");
    };
    assert_eq!(changed.name, called);
}

/// Checks that the account's recording its email address being changed says the email address hash
/// `hash`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its email address being
/// changed, or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its email address being changed says the email address hash {string}")]
fn its_email_address_being_changed_says_the_hash(world: &mut Accounts, hash: String) {
    let Event::EmailAddressChanged(changed) = world.first_recorded() else {
        panic!("it did not record its email address being changed");
    };
    assert_eq!(changed.email_address_hash, hash);
}

/// Checks that the account's recording a Google account being linked says the subject `subject`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not a Google account being
/// linked, or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its Google account being linked says the subject {string}")]
fn its_google_account_being_linked_says_the_subject(world: &mut Accounts, subject: String) {
    let Event::GoogleAccountLinked(linked) = world.first_recorded() else {
        panic!("it did not record a Google account being linked");
    };
    assert_eq!(linked.subject, subject);
}

/// Checks that the account's recording its being given a role says the role `role`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its being given a role,
/// or no role is called `role`, or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its being given a role says the role {string}")]
fn its_being_given_a_role_says_the_role(world: &mut Accounts, role: String) {
    let Event::RoleAdded(added) = world.first_recorded() else {
        panic!("it did not record its being given a role");
    };
    assert_eq!(added.role, role_named(&role).written());
}

/// Checks that the account's recording its losing a role says the role `role`.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not its losing a role, or
/// no role is called `role`, or it says another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its losing a role says the role {string}")]
fn its_losing_a_role_says_the_role(world: &mut Accounts, role: String) {
    let Event::RoleRemoved(removed) = world.first_recorded() else {
        panic!("it did not record its losing a role");
    };
    assert_eq!(removed.role, role_named(&role).written());
}

/// The key being made, as the first thing the account recorded.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not a key being made.
fn key_being_made(world: &Accounts) -> &ApiKeyCreated {
    let Event::ApiKeyCreated(created) = world.first_recorded() else {
        panic!("it did not record a key being made");
    };
    created
}

/// Checks that the key being made says the label `label`.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where it says otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key being made says the label {string}")]
fn the_key_being_made_says_the_label(world: &mut Accounts, label: String) {
    assert_eq!(key_being_made(world).label, label);
}

/// Checks that the key being made says the hash `hash`.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where it says otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key being made says the hash {string}")]
fn the_key_being_made_says_the_hash(world: &mut Accounts, hash: String) {
    assert_eq!(key_being_made(world).key_hash, hash);
}

/// Checks that the key being made says the scope `scope`.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where it says otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the key being made says the scope {string}")]
fn the_key_being_made_says_the_scope(world: &mut Accounts, scope: String) {
    assert_eq!(key_being_made(world).scope, scope);
}

/// Checks that the key being made says `count` requests a minute.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where it says otherwise.
#[then(expr = "the key being made says {int} requests a minute")]
fn the_key_being_made_says_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(key_being_made(world).per_minute.as_f64(), Some(count));
}

/// Checks that the key being made says `count` requests a day.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where it says otherwise.
#[then(expr = "the key being made says {int} requests a day")]
fn the_key_being_made_says_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(key_being_made(world).per_day.as_f64(), Some(count));
}

/// Checks that the key being made was caused by the account itself.
///
/// # Panics
///
/// As `key_being_made` does: where there is no account, or the first thing it recorded is not a key
/// being made; or where the scenario named no account, or the key being made was caused by another.
#[then("the key being made was caused by the account")]
fn the_key_being_made_was_caused_by_the_account(world: &mut Accounts) {
    assert_eq!(key_being_made(world).created_by, world.own_id());
}

/// Checks that the key being revoked is the one the scenario made.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not a key being revoked, or
/// it is another key.
#[then("the key being revoked says the key it was made as")]
fn the_key_being_revoked_says_the_key_it_was_made_as(world: &mut Accounts) {
    let Event::ApiKeyRevoked(revoked) = world.first_recorded() else {
        panic!("it did not record a key being revoked");
    };
    assert_eq!(revoked.key_id, A_KEY_ID);
}

/// The limits of a key being changed, as the first thing the account recorded.
///
/// # Panics
///
/// Where the scenario has no account, or the first thing it recorded is not the limits of a key
/// being changed.
fn limits_being_changed(world: &Accounts) -> &ApiKeyLimitsChanged {
    let Event::ApiKeyLimitsChanged(changed) = world.first_recorded() else {
        panic!("it did not record the limits of a key being changed");
    };
    changed
}

/// Checks that the limits being changed say `count` requests a minute.
///
/// # Panics
///
/// As `limits_being_changed` does: where there is no account, or the first thing it recorded is not
/// the limits of a key being changed; or where they say otherwise.
#[then(expr = "the limits being changed say {int} requests a minute")]
fn the_limits_being_changed_say_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(limits_being_changed(world).per_minute.as_f64(), Some(count));
}

/// Checks that the limits being changed say `count` requests a day.
///
/// # Panics
///
/// As `limits_being_changed` does: where there is no account, or the first thing it recorded is not
/// the limits of a key being changed; or where they say otherwise.
#[then(expr = "the limits being changed say {int} requests a day")]
fn the_limits_being_changed_say_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(limits_being_changed(world).per_day.as_f64(), Some(count));
}

/// Checks that the limits being changed were caused by the administrator who changed them.
///
/// # Panics
///
/// As `limits_being_changed` does: where there is no account, or the first thing it recorded is not
/// the limits of a key being changed; or where they were caused by another.
#[then("the limits being changed were caused by whoever changed them")]
fn the_limits_being_changed_were_caused_by_whoever_changed_them(world: &mut Accounts) {
    assert_eq!(limits_being_changed(world).created_by, THE_ADMINISTRATOR);
}

/// Checks that everything the account recorded was caused by `cause`.
///
/// # Panics
///
/// Where the scenario has no account, or it recorded nothing, or something it recorded was caused
/// by another, or the domain panics on writing it as JSON, which `Event::data` says never happens
/// in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Accounts, cause: String) {
    let recorded = world.account().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.data()["createdBy"], cause.as_str(), "{event:?}");
    }
}

/// Both ways what it recorded is written down: as JSON, which is how an event is kept, and as a
/// log shows it.
///
/// # Panics
///
/// Where the scenario has no account, or it recorded nothing, or something it recorded contains
/// `words`, or the domain panics on writing it as JSON, which `Event::data` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded does not contain {string}")]
fn what_it_recorded_does_not_contain(world: &mut Accounts, words: String) {
    let recorded = world.account().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        for written in [event.data().to_string(), format!("{event:?}")] {
            assert!(!written.contains(&words), "it recorded {written}");
        }
    }
}

// What it is -----------------------------------------------------------------------------------------

/// Checks that the account is reached at `written`.
///
/// # Panics
///
/// Where the scenario has no account, or it is reached at another, or the domain panics on saying
/// where, which `Account::email_address` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is reached at {string}")]
fn the_account_is_reached_at(world: &mut Accounts, written: String) {
    assert_eq!(world.account().email_address().as_str(), written);
}

/// Checks that the account is called `called`.
///
/// # Panics
///
/// Where the scenario has no account, or it is called otherwise, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is called {string}")]
fn the_account_is_called(world: &mut Accounts, called: String) {
    assert_eq!(
        world.account().name().map(PersonName::as_str),
        Some(called.as_str())
    );
}

/// Checks that the account has no name.
///
/// # Panics
///
/// Where the scenario has no account, or it has one.
#[then("the account has no name")]
fn the_account_has_no_name(world: &mut Accounts) {
    assert!(world.account().name().is_none());
}

/// Checks that the account is confirmed.
///
/// # Panics
///
/// Where the scenario has no account, or it is not.
#[then("the account is confirmed")]
fn the_account_is_confirmed(world: &mut Accounts) {
    assert!(world.account().confirmed());
}

/// Checks that the account is not confirmed.
///
/// # Panics
///
/// Where the scenario has no account, or it is.
#[then("the account is not confirmed")]
fn the_account_is_not_confirmed(world: &mut Accounts) {
    assert!(!world.account().confirmed());
}

/// Checks that the account has no password.
///
/// # Panics
///
/// Where the scenario has no account, or it has one.
#[then("the account has no password")]
fn the_account_has_no_password(world: &mut Accounts) {
    assert!(world.account().password_hash().is_none());
}

/// Checks that the account's password hash is `hash`.
///
/// # Panics
///
/// Where the scenario has no account, or it is another, or it has none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account's password hash is {string}")]
fn the_accounts_password_hash_is(world: &mut Accounts, hash: String) {
    assert_eq!(world.account().password_hash(), Some(hash.as_str()));
}

/// Checks that the account's password hash is the one a new password was set with.
///
/// # Panics
///
/// Where the scenario has no account, or it is another, or it has none.
#[then("the account's password hash is the one it was set with")]
fn the_accounts_password_hash_is_the_one_it_was_set_with(world: &mut Accounts) {
    assert_eq!(world.account().password_hash(), Some(A_NEW_PASSWORD_HASH));
}

/// Checks that the account's password hash is the one its password was hashed again with.
///
/// # Panics
///
/// Where the scenario has no account, or it is another, or it has none.
#[then("the account's password hash is the one it was hashed again with")]
fn the_accounts_password_hash_is_the_one_it_was_hashed_again_with(world: &mut Accounts) {
    assert_eq!(world.account().password_hash(), Some(A_BETTER_HASH));
}

/// Checks that the account's password was set at the moment written as `written`.
///
/// # Panics
///
/// Where the scenario has no account, or it was set at another, or never.
#[then(expr = "the account's password was set at {string}")]
fn the_accounts_password_was_set_at(world: &mut Accounts, written: String) {
    let set = world
        .account()
        .password_set_at()
        .map(ReadOnlyDate::to_iso_string);
    assert_eq!(set, Some(written));
}

/// Checks that the account's password was never set.
///
/// # Panics
///
/// Where the scenario has no account, or it was.
#[then("the account's password was never set")]
fn the_accounts_password_was_never_set(world: &mut Accounts) {
    assert!(world.account().password_set_at().is_none());
}

/// Checks that the move asked for as `reference` is to `written`.
///
/// # Panics
///
/// Where the scenario has no account, or it is to another address, or no move was asked for as
/// `reference`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the move asked for as {string} is to {string}")]
fn the_move_asked_for_is_to(world: &mut Accounts, reference: String, written: String) {
    let moved = world
        .account()
        .move_asked_for(&reference)
        .map(EmailAddress::as_str);
    assert_eq!(moved, Some(written.as_str()));
}

/// Checks that no move is asked for as `reference`.
///
/// # Panics
///
/// Where the scenario has no account, or one is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no move is asked for as {string}")]
fn no_move_is_asked_for_as(world: &mut Accounts, reference: String) {
    assert!(world.account().move_asked_for(&reference).is_none());
}

/// A copy of the account, rebuilt from its stream and everything it recorded since, to be asked
/// something without changing what a later step looks at.
///
/// # Panics
///
/// Where the scenario has no account or named none, or rebuilding the copy is refused.
fn copy_of_the_account(world: &Accounts) -> Account {
    let mut events = world.stream.clone();
    events.extend_from_slice(world.account().recorded());
    Account::from_stream(world.id().clone(), &events).expect("an account")
}

// Whether an account is linked is asked as anything else would ask it: by linking. Asked of a copy,
// rebuilt from everything the account has, so that asking changes nothing a later step looks at:
// the Google account it is linked to already records nothing, any other is refused, and one linked
// to none records it.
/// Checks that the account is linked to the Google account `subject`.
///
/// # Panics
///
/// Where the scenario has no account, or rebuilding a copy of it is refused, or it is linked to
/// another Google account or none, or the domain panics on linking the copy, which
/// `Account::link_google_account` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is linked to the Google account {string}")]
fn the_account_is_linked_to_the_google_account(world: &mut Accounts, subject: String) {
    let mut copy = copy_of_the_account(world);
    let linked = copy.link_google_account(&subject, moment(0));
    assert!(linked.is_ok(), "it is linked to another: {linked:?}");
    assert!(copy.recorded().is_empty(), "it was linked to none");
}

// Linking one records it only where none is linked. Asked of a copy, rebuilt from everything it
// has, since this time the answer that passes is the one that records something.
/// Checks that the account is linked to no Google account.
///
/// # Panics
///
/// Where the scenario has no account, or rebuilding a copy of it is refused, or linking the copy is
/// refused or records nothing, or the domain panics on linking it, which
/// `Account::link_google_account` says never happens in practice.
#[then("the account is linked to no Google account")]
fn the_account_is_linked_to_no_google_account(world: &mut Accounts) {
    let mut copy = copy_of_the_account(world);
    copy.link_google_account("a-google-account-never-seen", moment(0))
        .expect("a link");
    assert_eq!(copy.recorded().len(), 1);
}

// Asked through the account's own answer for each role, so that each is covered by name.
/// Whether the account holds the role `role`.
///
/// # Panics
///
/// Where the scenario has no account, or no role is called `role`.
fn holds(world: &Accounts, role: &str) -> bool {
    let account = world.account();
    match role_named(role) {
        Role::Administrator => account.is_administrator(),
        Role::AcWorldRankingOfficer => account.world_ranking_sports().contains(&"ac"),
        Role::GcWorldRankingOfficer => account.world_ranking_sports().contains(&"gc"),
    }
}

/// Checks that the account holds the role `role`.
///
/// # Panics
///
/// As `holds` does: where there is no account, or no role is called `role`; or where it does not
/// hold it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account holds the role {string}")]
fn the_account_holds_the_role(world: &mut Accounts, role: String) {
    assert!(holds(world, &role));
}

/// Checks that the account does not hold the role `role`.
///
/// # Panics
///
/// As `holds` does: where there is no account, or no role is called `role`; or where it holds it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account does not hold the role {string}")]
fn the_account_does_not_hold_the_role(world: &mut Accounts, role: String) {
    assert!(!holds(world, &role));
}

/// Checks that the account holds `count` keys.
///
/// # Panics
///
/// Where the scenario has no account, or it holds another number.
#[then(expr = "the account holds {int} key")]
#[then(expr = "the account holds {int} keys")]
fn the_account_holds_keys(world: &mut Accounts, count: usize) {
    assert_eq!(world.account().api_keys().len(), count);
}

/// Checks that the account holds no keys.
///
/// # Panics
///
/// Where the scenario has no account, or it holds one.
#[expect(
    clippy::assert_is_empty,
    reason = "`assert_eq!` would change the step's failure message"
)]
#[then("the account holds no keys")]
fn the_account_holds_no_keys(world: &mut Accounts) {
    assert!(world.account().api_keys().is_empty());
}

/// Checks that the key is revoked.
///
/// # Panics
///
/// As `key` does: where there is no account, or it holds no key made as the one the scenario makes;
/// or where the key is not revoked.
#[then("the key is revoked")]
fn the_key_is_revoked(world: &mut Accounts) {
    assert!(world.key().revoked);
}

/// Checks that the key is not revoked.
///
/// # Panics
///
/// As `key` does: where there is no account, or it holds no key made as the one the scenario makes;
/// or where the key is revoked.
#[then("the key is not revoked")]
fn the_key_is_not_revoked(world: &mut Accounts) {
    assert!(!world.key().revoked);
}

/// Checks that every key the account has is revoked, and that it has some, so that an account
/// with none does not pass.
///
/// # Panics
///
/// Where the scenario has no account, or it holds no keys, or one of them is not revoked.
#[then("every key the account has is revoked")]
fn every_key_the_account_has_is_revoked(world: &mut Accounts) {
    let keys = world.account().api_keys();
    assert!(!keys.is_empty(), "The account holds no keys.");
    for key in keys {
        assert!(key.revoked, "The key {} is not revoked.", key.id);
    }
}

/// Checks that the key is allowed `count` requests a minute.
///
/// # Panics
///
/// As `key` does: where there is no account, or it holds no key made as the one the scenario makes;
/// or where it is allowed another number.
#[then(expr = "the account's key is allowed {int} requests a minute")]
fn the_accounts_key_is_allowed_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(world.key().limits.per_minute(), count);
}

/// Checks that the key is allowed `count` requests a day.
///
/// # Panics
///
/// As `key` does: where there is no account, or it holds no key made as the one the scenario makes;
/// or where it is allowed another number.
#[then(expr = "the account's key is allowed {int} requests a day")]
fn the_accounts_key_is_allowed_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(world.key().limits.per_day(), count);
}

// Who asks, as the account says ----------------------------------------------------------------

/// Checks that the account asks as an administrator.
///
/// # Panics
///
/// Where the scenario has no account, or it does not.
#[then("the account asks as an administrator")]
fn the_account_asks_as_an_administrator(world: &mut Accounts) {
    assert!(world.account().asker().is_administrator());
}

/// Checks that the account does not ask as an administrator.
///
/// # Panics
///
/// Where the scenario has no account, or it does.
#[then("the account does not ask as an administrator")]
fn the_account_does_not_ask_as_an_administrator(world: &mut Accounts) {
    assert!(!world.account().asker().is_administrator());
}

/// Checks that the account asks as a world ranking officer.
///
/// # Panics
///
/// Where the scenario has no account, or it does not.
#[then("the account asks as a world ranking officer")]
fn the_account_asks_as_a_world_ranking_officer(world: &mut Accounts) {
    assert!(world.account().asker().is_world_ranking_officer());
}

/// Checks that the account does not ask as a world ranking officer.
///
/// # Panics
///
/// Where the scenario has no account, or it does.
#[then("the account does not ask as a world ranking officer")]
fn the_account_does_not_ask_as_a_world_ranking_officer(world: &mut Accounts) {
    assert!(!world.account().asker().is_world_ranking_officer());
}

/// Checks that the account asks as a world ranking officer for `sport`.
///
/// # Panics
///
/// Where the scenario has no account, or it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account asks as a world ranking officer for {string}")]
fn the_account_asks_as_a_world_ranking_officer_for(world: &mut Accounts, sport: String) {
    assert!(world.account().asker().looks_after(&sport));
}

/// Checks that the account does not ask as a world ranking officer for `sport`.
///
/// # Panics
///
/// Where the scenario has no account, or it does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account does not ask as a world ranking officer for {string}")]
fn the_account_does_not_ask_as_a_world_ranking_officer_for(world: &mut Accounts, sport: String) {
    assert!(!world.account().asker().looks_after(&sport));
}

/// Checks that the account asks as the account `written`.
///
/// # Panics
///
/// Where the scenario has no account, or `written` cannot be read as an account id, or it asks as
/// another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account asks as {string}")]
fn the_account_asks_as(world: &mut Accounts, written: String) {
    assert_eq!(world.account().asker().account(), &id_of(&written));
}

// What refused it --------------------------------------------------------------------------------

/// Checks that nothing was refused.
///
/// # Panics
///
/// Where something was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Accounts) {
    assert_eq!(world.refusal, None);
}

/// Checks that what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Accounts, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The features run are the
    // aggregate's, as `aggregate_features` chooses them.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/accounts/account"
    );
    futures::executor::block_on(Accounts::cucumber().fail_on_skipped().filter_run_and_exit(
        features,
        |feature, _, _| {
            feature
                .path
                .as_deref()
                .is_some_and(|path| aggregate_features::is_the_aggregates(path, file!()))
        },
    ));
}
