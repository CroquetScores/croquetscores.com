//! The steps of the account's features, one for each thing it can be asked: register, bring over,
//! confirm and the rest, carried out against `src/crates/domain/src/accounts/account.rs`. They are
//! together, in this file and its modules under `support/`, since what they share, who asks, the
//! stream the account is rebuilt from and what it is, is said in more than one of them, and a step
//! is defined once. The world, who asks, and what refused it are here; the stream, what it is
//! asked, what it recorded and what it is are in the modules, a part to each, since one file of
//! 2,000 lines was too long to read. Not a harness of cargo's: cucumber reads the features and
//! calls these, and there are no tests besides (`AI.md` section 1).
use crate::support::aggregate_features;

// The steps of each part of what the account's features say, kept apart so that each can be read
// alone.
#[path = "support/asked.rs"]
mod asked;
#[path = "support/recorded.rs"]
mod recorded;
#[path = "support/stream.rs"]
mod stream;
#[path = "support/what_it_is.rs"]
mod what_it_is;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use croquetscores_domain::accounts::account::{Account, AccountError, AccountId, ApiKeyOfAccount};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then};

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

/// What the runner carries out of these steps: the aggregate's features, as
/// `aggregate_features` chooses them among those of its folder.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::aggregate::<Accounts>("specs/domain/accounts/account", |path| {
        aggregate_features::is_the_aggregates(path, file!())
    })
}
