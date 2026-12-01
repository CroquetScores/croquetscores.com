// The steps of the account's features, one for each thing it can be asked: register, bring over,
// confirm and the rest, carried out against rust/crates/domain/src/accounts/account.rs. They are
// together in one file since what they share, who asks, the stream the account is rebuilt from
// and what it is, is said in more than one of them, and a step is defined once. Not a harness of
// cargo's: cucumber reads the features and calls these, and there are no tests besides (AI.md
// section 1).
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::account::ApiKeyId;
use croquetscores_domain::accounts::account::{Account, AccountError};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::common::read_only_date::ReadOnlyDate;
use croquetscores_domain::events::{
    AccountBroughtOver, AccountForgotten, AccountRegistered, ApiKeyCreated, ApiKeyLimitsChanged,
    ApiKeyRevoked, EmailAddressChangeAsked, EmailAddressChanged, EmailAddressConfirmed, Event,
    GoogleAccountLinked, NameChanged, Number, PasswordHashedAgain, PasswordSet, RoleAdded,
    RoleRemoved,
};
use cucumber::{World, given, then, when};

// What a scenario that does not say is confirmed as, confirmed with and brought over with: what
// was typed is not what that scenario is about.
const A_NAME: &str = "Sam Someone";
// The id the one key a scenario about keys makes is given, so that steps can name it.
const A_KEY_ID: &str = "api-key/7c9e6679-7425-40de-944b-e07fc1f90ae7";
const A_KEY_HASH: &str = "the-hash-of-a-key";
const AN_OLD_SITE_HASH: &str = "$old-site$stand-in";
// Somebody other than the account, for a scenario that does not say who asked because who did is
// not what it is about.
const SOMEBODY_ELSE: &str = "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b";
const THE_ADMINISTRATOR: &str = "account/9b2f1c4e-6d3a-4e8b-a1c7-5f0e2d4b6a80";

// An account is only ever given a hash, so what matters of this one is that it is not the
// password; how it was made does not.
fn hash_of(password: &str) -> String {
    let mut hasher = DefaultHasher::new();
    password.hash(&mut hasher);
    format!("stand-in${:016x}", hasher.finish())
}

// Written out as hashes rather than made from a password: nothing here is a password, and
// hashing a literal makes code scanning read it as a hard-coded one.
fn a_password_hash() -> String {
    "stand-in$the-first-hash".to_string()
}

fn a_better_hash() -> String {
    "stand-in$the-better-hash".to_string()
}

fn a_new_password_hash() -> String {
    "stand-in$the-later-hash".to_string()
}

// The scenario's hash of an email address, a stand-in since the account only carries it.
fn address_hash_of(address: &str) -> String {
    format!("stand-in${}", address.to_lowercase())
}

// A role as a feature names it, and as the account knows it.
fn role_named(name: &str) -> Role {
    match name {
        "Administrator" => Role::Administrator,
        "AC World Ranking Officer" => Role::AcWorldRankingOfficer,
        "GC World Ranking Officer" => Role::GcWorldRankingOfficer,
        other => panic!("there is no role called {other}"),
    }
}

fn id_of(written: &str) -> AccountId {
    AccountId::read(written).expect("an account id")
}

fn moment(count: i64) -> ReadOnlyDate {
    ReadOnlyDate::from_millis(count).expect("a moment")
}

#[derive(Debug, Default, World)]
struct Accounts {
    id: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    // Who asks, where somebody other than the account does: giving it a role, or taking one
    // away.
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
    // What refused it, where something did.
    refusal: Option<String>,
}

impl Accounts {
    fn id(&self) -> AccountId {
        self.id.clone().expect("no account was named")
    }

    fn own_id(&self) -> String {
        self.id().to_string()
    }

    fn now(&self) -> ReadOnlyDate {
        self.moment.expect("no moment was named")
    }

    fn account(&self) -> &Account {
        self.account
            .as_ref()
            .unwrap_or_else(|| panic!("there is no account: {:?}", self.refusal))
    }

    fn asker(&self) -> AccountId {
        self.asked_by
            .as_ref()
            .map_or_else(|| id_of(SOMEBODY_ELSE), |asker| asker.account().clone())
    }

    fn address_hash(&self, address: &str) -> String {
        self.email_address_hash
            .clone()
            .unwrap_or_else(|| address_hash_of(address))
    }

    fn push(&mut self, event: Event) {
        self.stream.push(event);
    }

    // Asking an account something may be refused, and the scenario says whether it expects that,
    // so a refusal is kept rather than raised.
    fn ask(&mut self, asking: impl FnOnce(&mut Account, &Accounts) -> Result<(), AccountError>) {
        let mut account = self.account.take().expect("there is no account");
        let result = asking(&mut account, self);
        self.account = Some(account);
        if let Err(refusal) = result {
            self.refusal = Some(refusal.code().to_owned());
        }
    }

    fn first_recorded(&self) -> &Event {
        self.account()
            .recorded()
            .first()
            .expect("it recorded nothing")
    }

    fn key(&self) -> &croquetscores_domain::accounts::account::ApiKeyOfAccount {
        self.account()
            .api_keys()
            .iter()
            .find(|key| key.id == A_KEY_ID)
            .expect("the account has no such key")
    }
}

fn address(written: &str) -> EmailAddress {
    EmailAddress::from(written).expect("an email address")
}

fn name(written: &str) -> PersonName {
    PersonName::from(written).expect("a name")
}

// Who asks ---------------------------------------------------------------------------------

#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Accounts, account: String) {
    world.asked_by = Some(Asker::Account(id_of(&account)));
}

#[given(expr = "it is asked for by {string}, who is a world ranking officer for {string}")]
fn it_is_asked_for_by_an_officer(world: &mut Accounts, account: String, sport: String) {
    world.asked_by = Some(Asker::WorldRankingOfficer {
        account: id_of(&account),
        sports: vec![sport],
    });
}

#[given(expr = "it is asked for by {string}, who administers the site")]
fn it_is_asked_for_by_an_administrator(world: &mut Accounts, account: String) {
    world.asked_by = Some(Asker::Administrator(id_of(&account)));
}

// What a step says beside what it is about ------------------------------------------------------

#[given(expr = "the account {string}")]
fn the_account(world: &mut Accounts, written: String) {
    world.id = Some(id_of(&written));
}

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

fn registered(world: &Accounts, written: &str) -> Event {
    Event::AccountRegistered(AccountRegistered {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        email_address: written.to_owned(),
        email_address_hash: world.address_hash(written),
    })
}

#[given(expr = "a stream where an account was registered at {string}")]
fn a_stream_where_an_account_was_registered(world: &mut Accounts, written: String) {
    let event = registered(world, &written);
    world.push(event);
}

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
            .unwrap_or_else(|| AN_OLD_SITE_HASH.to_owned()),
    });
    world.push(event);
}

fn confirmed(world: &Accounts, name: &str, password_hash: Option<String>) -> Event {
    Event::EmailAddressConfirmed(EmailAddressConfirmed {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        name: name.to_owned(),
        password_hash,
    })
}

#[given(expr = "its email address was confirmed as {string}")]
fn its_email_address_was_confirmed_as(world: &mut Accounts, written: String) {
    let event = confirmed(world, &written, Some(a_password_hash()));
    world.push(event);
}

#[given(expr = "its email address was confirmed with the password hash {string}")]
fn its_email_address_was_confirmed_with_the_password_hash(world: &mut Accounts, hash: String) {
    let event = confirmed(world, A_NAME, Some(hash));
    world.push(event);
}

#[given("its email address was confirmed with no password")]
fn its_email_address_was_confirmed_with_no_password(world: &mut Accounts) {
    let event = confirmed(world, A_NAME, None);
    world.push(event);
}

#[given(expr = "its name was changed to {string}")]
fn its_name_was_changed_to(world: &mut Accounts, written: String) {
    let event = Event::NameChanged(NameChanged {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        name: written,
    });
    world.push(event);
}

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

#[given("its password was hashed again")]
fn its_password_was_hashed_again(world: &mut Accounts) {
    let event = Event::PasswordHashedAgain(PasswordHashedAgain {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        password_hash: a_better_hash(),
    });
    world.push(event);
}

#[given("a new password was set on the account")]
fn a_new_password_was_set_on_the_account(world: &mut Accounts) {
    let event = Event::PasswordSet(PasswordSet {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        password_hash: a_new_password_hash(),
    });
    world.push(event);
}

#[given(expr = "the role {string} was added to it")]
fn the_role_was_added_to_it(world: &mut Accounts, role: String) {
    let event = Event::RoleAdded(RoleAdded {
        created_by: world.asker().to_string(),
        occurred_at: world.now().to_iso_string(),
        role: role_named(&role).written().to_owned(),
    });
    world.push(event);
}

#[given(expr = "the role {string} was removed from it")]
fn the_role_was_removed_from_it(world: &mut Accounts, role: String) {
    let event = Event::RoleRemoved(RoleRemoved {
        created_by: world.asker().to_string(),
        occurred_at: world.now().to_iso_string(),
        role: role_named(&role).written().to_owned(),
    });
    world.push(event);
}

#[given(expr = "the Google account {string} was linked to it")]
fn the_google_account_was_linked_to_it(world: &mut Accounts, subject: String) {
    let event = Event::GoogleAccountLinked(GoogleAccountLinked {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        subject,
    });
    world.push(event);
}

#[given("it was forgotten")]
#[given("a stream that begins with the account being forgotten")]
fn it_was_forgotten(world: &mut Accounts) {
    let event = Event::AccountForgotten(AccountForgotten {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
    });
    world.push(event);
}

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

#[given("the key was revoked")]
fn the_key_was_revoked(world: &mut Accounts) {
    let event = Event::ApiKeyRevoked(ApiKeyRevoked {
        created_by: world.own_id(),
        occurred_at: world.now().to_iso_string(),
        key_id: A_KEY_ID.to_owned(),
    });
    world.push(event);
}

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

fn number_of(count: f64) -> Number {
    #[allow(clippy::cast_possible_truncation)]
    Number::from(count as i64)
}

// What was kept, written over after the fact, so that a stream is one the old site would have
// refused. Said of the last thing kept, which is what the scenario has just made.
fn last_kept(world: &mut Accounts) -> &mut Event {
    world.stream.last_mut().expect("nothing has been kept")
}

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

#[given(expr = "the last thing kept has the name {string}")]
fn the_last_thing_kept_has_the_name(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::EmailAddressConfirmed(kept) => kept.name = written,
        Event::AccountBroughtOver(kept) => kept.name = written,
        Event::NameChanged(kept) => kept.name = written,
        other => panic!("it has no name: {other:?}"),
    }
}

#[given(expr = "the last thing kept has the scope {string}")]
fn the_last_thing_kept_has_the_scope(world: &mut Accounts, written: String) {
    match last_kept(world) {
        Event::ApiKeyCreated(kept) => kept.scope = written,
        other => panic!("it has no scope: {other:?}"),
    }
}

#[given(expr = "the last thing kept has {int} requests a minute")]
fn the_last_thing_kept_has_requests_a_minute(world: &mut Accounts, count: i64) {
    match last_kept(world) {
        Event::ApiKeyCreated(kept) => kept.per_minute = Number::from(count),
        Event::ApiKeyLimitsChanged(kept) => kept.per_minute = Number::from(count),
        other => panic!("it has no limits: {other:?}"),
    }
}

// Rebuilding ------------------------------------------------------------------------------------

#[given("the account is rebuilt from the stream")]
#[when("the account is rebuilt from the stream")]
fn the_account_is_rebuilt_from_the_stream(world: &mut Accounts) {
    match Account::from_stream(world.id(), &world.stream) {
        Ok(account) => world.account = Some(account),
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

// What is asked ---------------------------------------------------------------------------------

#[when(expr = "an account is registered at {string}")]
fn an_account_is_registered_at(world: &mut Accounts, written: String) {
    let hash = world.address_hash(&written);
    world.account = Some(Account::register(
        world.id(),
        &address(&written),
        &hash,
        world.now(),
    ));
}

#[when(expr = "an account is brought over at {string}")]
fn an_account_is_brought_over_at(world: &mut Accounts, written: String) {
    let hash = world.address_hash(&written);
    let password_hash = world
        .password_hash
        .clone()
        .unwrap_or_else(|| AN_OLD_SITE_HASH.to_owned());
    let called = name(world.name.as_deref().expect("no name was given"));
    world.account = Some(Account::bring_over(
        world.id(),
        &called,
        &address(&written),
        &hash,
        &password_hash,
        world.now(),
    ));
}

fn confirm(world: &mut Accounts, called: &str, password_hash: Option<String>) {
    let at = world.now();
    world.ask(|account, _| account.confirm(&name(called), password_hash.as_deref(), at));
}

#[when(expr = "the account's email address is confirmed as {string}")]
fn the_accounts_email_address_is_confirmed_as(world: &mut Accounts, called: String) {
    confirm(world, &called, Some(a_password_hash()));
}

#[when(expr = "the account's email address is confirmed with the password hash {string}")]
fn the_accounts_email_address_is_confirmed_with_the_password_hash(
    world: &mut Accounts,
    hash: String,
) {
    confirm(world, A_NAME, Some(hash));
}

#[when("the account's email address is confirmed with no password")]
fn the_accounts_email_address_is_confirmed_with_no_password(world: &mut Accounts) {
    confirm(world, A_NAME, None);
}

#[when(expr = "the account's email address is confirmed with the password {string}")]
fn the_accounts_email_address_is_confirmed_with_the_password(
    world: &mut Accounts,
    password: String,
) {
    confirm(world, A_NAME, Some(hash_of(&password)));
}

#[when(expr = "the account's name is changed to {string}")]
fn the_accounts_name_is_changed_to(world: &mut Accounts, called: String) {
    let at = world.now();
    world.ask(|account, _| account.change_name(&name(&called), at));
}

#[when(expr = "moving the account to {string} is asked for")]
fn moving_the_account_is_asked_for(world: &mut Accounts, written: String) {
    let at = world.now();
    world.ask(|account, world| {
        let reference = world.reference.as_deref().expect("no reference was given");
        account.ask_to_change_email_address(&address(&written), reference, at)
    });
}

#[when(expr = "the account is moved to {string}")]
fn the_account_is_moved_to(world: &mut Accounts, written: String) {
    let at = world.now();
    world.ask(|account, world| {
        let hash = world.address_hash(&written);
        account.change_email_address(&address(&written), &hash, at)
    });
}

#[when("the account is signed in to")]
fn the_account_is_signed_in_to(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.sign_in(at));
}

#[when("a new password is set on the account")]
fn a_new_password_is_set_on_the_account(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.set_new_password(&a_new_password_hash(), at));
}

#[when(expr = "the new password {string} is set on the account")]
fn the_new_password_is_set_on_the_account(world: &mut Accounts, password: String) {
    let at = world.now();
    world.ask(|account, _| account.set_new_password(&hash_of(&password), at));
}

#[when("its password is hashed again")]
fn its_password_is_hashed_again(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| account.hash_password_again(&a_better_hash(), at));
}

#[when(expr = "its password {string} is hashed again")]
fn its_password_is_hashed_again_as(world: &mut Accounts, password: String) {
    let at = world.now();
    world.ask(|account, _| account.hash_password_again(&hash_of(&password), at));
}

#[when(expr = "the Google account {string} is linked to the account")]
fn the_google_account_is_linked_to_the_account(world: &mut Accounts, subject: String) {
    let at = world.now();
    world.ask(|account, _| account.link_google_account(&subject, at));
}

#[when(expr = "the role {string} is added to the account")]
fn the_role_is_added_to_the_account(world: &mut Accounts, role: String) {
    let (at, by) = (world.now(), world.asker());
    world.ask(|account, _| account.add_role(role_named(&role), &by, at));
}

#[when(expr = "the role {string} is removed from the account")]
fn the_role_is_removed_from_the_account(world: &mut Accounts, role: String) {
    let (at, by) = (world.now(), world.asker());
    world.ask(|account, _| account.remove_role(role_named(&role), &by, at));
}

#[when(expr = "the account makes a key labelled {string}")]
fn the_account_makes_a_key_labelled(world: &mut Accounts, label: String) {
    let at = world.now();
    world.ask(|account, _| {
        account.create_api_key(
            &ApiKeyId::read(A_KEY_ID).expect("a key id"),
            A_KEY_HASH,
            &ApiKeyLabel::from(&label).expect("a label"),
            ApiKeyScope::from("read-and-write").expect("a scope"),
            None,
            &ApiKeyLimits::usual(),
            at,
        )
    });
}

#[when("the account revokes the key")]
fn the_account_revokes_the_key(world: &mut Accounts) {
    let at = world.now();
    world
        .ask(|account, _| account.revoke_api_key(&ApiKeyId::read(A_KEY_ID).expect("a key id"), at));
}

#[when("the limits of the key are changed")]
fn the_limits_of_the_key_are_changed(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, world| {
        let limits = ApiKeyLimits::from(
            world.per_minute.expect("no limit a minute was given"),
            world.per_day.expect("no limit a day was given"),
        )
        .expect("limits");
        account.change_api_key_limits(
            &ApiKeyId::read(A_KEY_ID).expect("a key id"),
            &limits,
            &id_of(THE_ADMINISTRATOR),
            at,
        )
    });
}

#[when("the account is forgotten")]
fn the_account_is_forgotten(world: &mut Accounts) {
    let at = world.now();
    world.ask(|account, _| {
        account.forget(at);
        Ok(())
    });
}

// What it recorded --------------------------------------------------------------------------------

#[then(expr = "it has recorded {int} event")]
#[then(expr = "it has recorded {int} events")]
fn it_has_recorded_events(world: &mut Accounts, count: usize) {
    assert_eq!(world.account().recorded().len(), count);
}

fn first_is(world: &Accounts, is_it: impl Fn(&Event) -> bool) {
    let first = world.first_recorded();
    assert!(is_it(first), "it recorded {first:?}");
}

#[then("the first thing it recorded is its registering")]
fn first_is_registering(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountRegistered(_)));
}

#[then("the first thing it recorded is its being brought over")]
fn first_is_being_brought_over(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountBroughtOver(_)));
}

#[then("the first thing it recorded is its email address being confirmed")]
fn first_is_being_confirmed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressConfirmed(_))
    });
}

#[then("the first thing it recorded is its name being changed")]
fn first_is_name_being_changed(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::NameChanged(_)));
}

#[then("the first thing it recorded is a move being asked for")]
fn first_is_a_move_being_asked_for(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressChangeAsked(_))
    });
}

#[then("the first thing it recorded is its email address being changed")]
fn first_is_email_address_being_changed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::EmailAddressChanged(_))
    });
}

#[then("the first thing it recorded is its signing in")]
fn first_is_signing_in(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::SignedIn(_)));
}

#[then("the first thing it recorded is its password being set")]
fn first_is_password_being_set(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::PasswordSet(_)));
}

#[then("the first thing it recorded is its password being hashed again")]
fn first_is_password_being_hashed_again(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::PasswordHashedAgain(_))
    });
}

#[then("the first thing it recorded is a Google account being linked")]
fn first_is_a_google_account_being_linked(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::GoogleAccountLinked(_))
    });
}

#[then("the first thing it recorded is its being given a role")]
fn first_is_being_given_a_role(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::RoleAdded(_)));
}

#[then("the first thing it recorded is its losing a role")]
fn first_is_losing_a_role(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::RoleRemoved(_)));
}

#[then("the first thing it recorded is a key being made")]
fn first_is_a_key_being_made(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::ApiKeyCreated(_)));
}

#[then("the first thing it recorded is a key being revoked")]
fn first_is_a_key_being_revoked(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::ApiKeyRevoked(_)));
}

#[then("the first thing it recorded is the limits of a key being changed")]
fn first_is_the_limits_being_changed(world: &mut Accounts) {
    first_is(world, |event| {
        matches!(event, Event::ApiKeyLimitsChanged(_))
    });
}

#[then("the first thing it recorded is its being forgotten")]
fn first_is_being_forgotten(world: &mut Accounts) {
    first_is(world, |event| matches!(event, Event::AccountForgotten(_)));
}

#[then(expr = "its registering says the email address hash {string}")]
fn its_registering_says_the_email_address_hash(world: &mut Accounts, hash: String) {
    let Event::AccountRegistered(registered) = world.first_recorded() else {
        panic!("it did not record its registering");
    };
    assert_eq!(registered.email_address_hash, hash);
}

#[then(expr = "its being brought over says the email address hash {string}")]
fn its_being_brought_over_says_the_email_address_hash(world: &mut Accounts, hash: String) {
    let Event::AccountBroughtOver(brought) = world.first_recorded() else {
        panic!("it did not record its being brought over");
    };
    assert_eq!(brought.email_address_hash, hash);
}

#[then(expr = "its name being changed says the name {string}")]
fn its_name_being_changed_says_the_name(world: &mut Accounts, called: String) {
    let Event::NameChanged(changed) = world.first_recorded() else {
        panic!("it did not record its name being changed");
    };
    assert_eq!(changed.name, called);
}

#[then(expr = "its email address being changed says the email address hash {string}")]
fn its_email_address_being_changed_says_the_hash(world: &mut Accounts, hash: String) {
    let Event::EmailAddressChanged(changed) = world.first_recorded() else {
        panic!("it did not record its email address being changed");
    };
    assert_eq!(changed.email_address_hash, hash);
}

#[then(expr = "its Google account being linked says the subject {string}")]
fn its_google_account_being_linked_says_the_subject(world: &mut Accounts, subject: String) {
    let Event::GoogleAccountLinked(linked) = world.first_recorded() else {
        panic!("it did not record a Google account being linked");
    };
    assert_eq!(linked.subject, subject);
}

#[then(expr = "its being given a role says the role {string}")]
fn its_being_given_a_role_says_the_role(world: &mut Accounts, role: String) {
    let Event::RoleAdded(added) = world.first_recorded() else {
        panic!("it did not record its being given a role");
    };
    assert_eq!(added.role, role_named(&role).written());
}

#[then(expr = "its losing a role says the role {string}")]
fn its_losing_a_role_says_the_role(world: &mut Accounts, role: String) {
    let Event::RoleRemoved(removed) = world.first_recorded() else {
        panic!("it did not record its losing a role");
    };
    assert_eq!(removed.role, role_named(&role).written());
}

fn key_being_made(world: &Accounts) -> &ApiKeyCreated {
    let Event::ApiKeyCreated(created) = world.first_recorded() else {
        panic!("it did not record a key being made");
    };
    created
}

#[then(expr = "the key being made says the label {string}")]
fn the_key_being_made_says_the_label(world: &mut Accounts, label: String) {
    assert_eq!(key_being_made(world).label, label);
}

#[then(expr = "the key being made says the hash {string}")]
fn the_key_being_made_says_the_hash(world: &mut Accounts, hash: String) {
    assert_eq!(key_being_made(world).key_hash, hash);
}

#[then(expr = "the key being made says the scope {string}")]
fn the_key_being_made_says_the_scope(world: &mut Accounts, scope: String) {
    assert_eq!(key_being_made(world).scope, scope);
}

#[then(expr = "the key being made says {int} requests a minute")]
fn the_key_being_made_says_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(key_being_made(world).per_minute.as_f64(), Some(count));
}

#[then(expr = "the key being made says {int} requests a day")]
fn the_key_being_made_says_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(key_being_made(world).per_day.as_f64(), Some(count));
}

#[then("the key being made was caused by the account")]
fn the_key_being_made_was_caused_by_the_account(world: &mut Accounts) {
    assert_eq!(key_being_made(world).created_by, world.own_id());
}

#[then("the key being revoked says the key it was made as")]
fn the_key_being_revoked_says_the_key_it_was_made_as(world: &mut Accounts) {
    let Event::ApiKeyRevoked(revoked) = world.first_recorded() else {
        panic!("it did not record a key being revoked");
    };
    assert_eq!(revoked.key_id, A_KEY_ID);
}

fn limits_being_changed(world: &Accounts) -> &ApiKeyLimitsChanged {
    let Event::ApiKeyLimitsChanged(changed) = world.first_recorded() else {
        panic!("it did not record the limits of a key being changed");
    };
    changed
}

#[then(expr = "the limits being changed say {int} requests a minute")]
fn the_limits_being_changed_say_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(limits_being_changed(world).per_minute.as_f64(), Some(count));
}

#[then(expr = "the limits being changed say {int} requests a day")]
fn the_limits_being_changed_say_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(limits_being_changed(world).per_day.as_f64(), Some(count));
}

#[then("the limits being changed were caused by whoever changed them")]
fn the_limits_being_changed_were_caused_by_whoever_changed_them(world: &mut Accounts) {
    assert_eq!(limits_being_changed(world).created_by, THE_ADMINISTRATOR);
}

#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Accounts, cause: String) {
    let recorded = world.account().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.data()["createdBy"], cause.as_str(), "{event:?}");
    }
}

// Both ways what it recorded is written down: as JSON, which is how an event is kept, and as a
// log shows it.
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

#[then(expr = "the account is reached at {string}")]
fn the_account_is_reached_at(world: &mut Accounts, written: String) {
    assert_eq!(world.account().email_address().as_str(), written);
}

#[then(expr = "the account is called {string}")]
fn the_account_is_called(world: &mut Accounts, called: String) {
    assert_eq!(
        world.account().name().map(PersonName::as_str),
        Some(called.as_str())
    );
}

#[then("the account has no name")]
fn the_account_has_no_name(world: &mut Accounts) {
    assert!(world.account().name().is_none());
}

#[then("the account is confirmed")]
fn the_account_is_confirmed(world: &mut Accounts) {
    assert!(world.account().confirmed());
}

#[then("the account is not confirmed")]
fn the_account_is_not_confirmed(world: &mut Accounts) {
    assert!(!world.account().confirmed());
}

#[then("the account has no password")]
fn the_account_has_no_password(world: &mut Accounts) {
    assert!(world.account().password_hash().is_none());
}

#[then(expr = "the account's password hash is {string}")]
fn the_accounts_password_hash_is(world: &mut Accounts, hash: String) {
    assert_eq!(world.account().password_hash(), Some(hash.as_str()));
}

#[then("the account's password hash is the one it was set with")]
fn the_accounts_password_hash_is_the_one_it_was_set_with(world: &mut Accounts) {
    assert_eq!(
        world.account().password_hash(),
        Some(a_new_password_hash().as_str())
    );
}

#[then("the account's password hash is the one it was hashed again with")]
fn the_accounts_password_hash_is_the_one_it_was_hashed_again_with(world: &mut Accounts) {
    assert_eq!(
        world.account().password_hash(),
        Some(a_better_hash().as_str())
    );
}

#[then(expr = "the account's password was set at {string}")]
fn the_accounts_password_was_set_at(world: &mut Accounts, written: String) {
    let set = world
        .account()
        .password_set_at()
        .map(ReadOnlyDate::to_iso_string);
    assert_eq!(set, Some(written));
}

#[then("the account's password was never set")]
fn the_accounts_password_was_never_set(world: &mut Accounts) {
    assert!(world.account().password_set_at().is_none());
}

#[then(expr = "the move asked for as {string} is to {string}")]
fn the_move_asked_for_is_to(world: &mut Accounts, reference: String, written: String) {
    let moved = world
        .account()
        .move_asked_for(&reference)
        .map(EmailAddress::as_str);
    assert_eq!(moved, Some(written.as_str()));
}

#[then(expr = "no move is asked for as {string}")]
fn no_move_is_asked_for_as(world: &mut Accounts, reference: String) {
    assert!(world.account().move_asked_for(&reference).is_none());
}

// Whether an account is linked is asked as anything else would ask it: by linking. Asked of a copy,
// rebuilt from everything the account has, so that asking changes nothing a later step looks at:
// the Google account it is linked to already records nothing, any other is refused, and one linked
// to none records it.
#[then(expr = "the account is linked to the Google account {string}")]
fn the_account_is_linked_to_the_google_account(world: &mut Accounts, subject: String) {
    let mut events = world.stream.clone();
    events.extend_from_slice(world.account().recorded());
    let mut copy = Account::from_stream(world.id(), &events).expect("an account");
    let linked = copy.link_google_account(&subject, moment(0));
    assert!(linked.is_ok(), "it is linked to another: {linked:?}");
    assert!(copy.recorded().is_empty(), "it was linked to none");
}

// Linking one records it only where none is linked. Asked of a copy, rebuilt from everything it
// has, since this time the answer that passes is the one that records something.
#[then("the account is linked to no Google account")]
fn the_account_is_linked_to_no_google_account(world: &mut Accounts) {
    let mut events = world.stream.clone();
    events.extend_from_slice(world.account().recorded());
    let mut copy = Account::from_stream(world.id(), &events).expect("an account");
    copy.link_google_account("a-google-account-never-seen", moment(0))
        .expect("a link");
    assert_eq!(copy.recorded().len(), 1);
}

// Asked through the account's own answer for each role, so that each is covered by name.
fn holds(world: &Accounts, role: &str) -> bool {
    let account = world.account();
    match role_named(role) {
        Role::Administrator => account.is_administrator(),
        Role::AcWorldRankingOfficer => account.world_ranking_sports().contains(&"ac"),
        Role::GcWorldRankingOfficer => account.world_ranking_sports().contains(&"gc"),
    }
}

#[then(expr = "the account holds the role {string}")]
fn the_account_holds_the_role(world: &mut Accounts, role: String) {
    assert!(holds(world, &role));
}

#[then(expr = "the account does not hold the role {string}")]
fn the_account_does_not_hold_the_role(world: &mut Accounts, role: String) {
    assert!(!holds(world, &role));
}

#[then(expr = "the account holds {int} key")]
fn the_account_holds_keys(world: &mut Accounts, count: usize) {
    assert_eq!(world.account().api_keys().len(), count);
}

#[then("the account holds no keys")]
fn the_account_holds_no_keys(world: &mut Accounts) {
    assert!(world.account().api_keys().is_empty());
}

#[then("the key is revoked")]
fn the_key_is_revoked(world: &mut Accounts) {
    assert!(world.key().revoked);
}

#[then(expr = "the account's key is allowed {int} requests a minute")]
fn the_accounts_key_is_allowed_requests_a_minute(world: &mut Accounts, count: f64) {
    assert_eq!(world.key().limits.per_minute(), count);
}

#[then(expr = "the account's key is allowed {int} requests a day")]
fn the_accounts_key_is_allowed_requests_a_day(world: &mut Accounts, count: f64) {
    assert_eq!(world.key().limits.per_day(), count);
}

// Who asks, as the account says ----------------------------------------------------------------

#[then("the account asks as an administrator")]
fn the_account_asks_as_an_administrator(world: &mut Accounts) {
    assert!(world.account().asker().is_administrator());
}

#[then("the account does not ask as an administrator")]
fn the_account_does_not_ask_as_an_administrator(world: &mut Accounts) {
    assert!(!world.account().asker().is_administrator());
}

#[then("the account asks as a world ranking officer")]
fn the_account_asks_as_a_world_ranking_officer(world: &mut Accounts) {
    assert!(world.account().asker().is_world_ranking_officer());
}

#[then("the account does not ask as a world ranking officer")]
fn the_account_does_not_ask_as_a_world_ranking_officer(world: &mut Accounts) {
    assert!(!world.account().asker().is_world_ranking_officer());
}

#[then(expr = "the account asks as a world ranking officer for {string}")]
fn the_account_asks_as_a_world_ranking_officer_for(world: &mut Accounts, sport: String) {
    assert!(world.account().asker().looks_after(&sport));
}

#[then(expr = "the account does not ask as a world ranking officer for {string}")]
fn the_account_does_not_ask_as_a_world_ranking_officer_for(world: &mut Accounts, sport: String) {
    assert!(!world.account().asker().looks_after(&sport));
}

#[then(expr = "the account asks as {string}")]
fn the_account_asks_as(world: &mut Accounts, written: String) {
    assert_eq!(world.account().asker().account(), &id_of(&written));
}

// What refused it --------------------------------------------------------------------------------

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Accounts) {
    assert_eq!(world.refusal, None);
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Accounts, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A feature with steps of
    // its own beside it, as the aggregate's id and value objects have, is run by that target, and
    // every other feature in this folder and beneath it is the aggregate's. These steps are not
    // another target's, so a feature named after them is run here and not left to nobody.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/account"
    );
    futures::executor::block_on(Accounts::cucumber().fail_on_skipped().filter_run_and_exit(
        features,
        |feature, _, _| {
            feature.path.as_ref().is_some_and(|path| {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or_default();
                let steps = path.with_file_name(format!("{stem}.steps.rs"));
                !steps.exists() || steps.file_name() == std::path::Path::new(file!()).file_name()
            })
        },
    ));
}
