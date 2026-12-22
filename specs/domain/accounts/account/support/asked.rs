//! The steps of the account's features about what it is asked.

use std::str::FromStr;

use croquetscores_domain::accounts::account::{Account, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use cucumber::when;

use super::{
    A_BETTER_HASH, A_KEY_HASH, A_KEY_ID, A_NAME, A_NEW_PASSWORD_HASH, A_PASSWORD_HASH,
    AN_IMPORTED_HASH, Accounts, THE_ADMINISTRATOR, address, hash_of, id_of, name, role_named,
};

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
