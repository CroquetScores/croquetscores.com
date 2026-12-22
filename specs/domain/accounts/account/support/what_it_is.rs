//! The steps of the account's features about what it is, and who asks as the account
//! says.

use croquetscores_domain::accounts::account::Account;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::then;

use super::{A_BETTER_HASH, A_NEW_PASSWORD_HASH, Accounts, id_of, moment, role_named};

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
