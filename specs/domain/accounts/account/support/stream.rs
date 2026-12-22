//! The steps of the account's features about the stream it is rebuilt from, and the
//! rebuilding.

use croquetscores_domain::accounts::account::Account;
use croquetscores_domain::events::{
    AccountBroughtOver, AccountForgotten, AccountRegistered, ApiKeyCreated, ApiKeyLimitsChanged,
    ApiKeyRevoked, EmailAddressChangeAsked, EmailAddressChanged, EmailAddressConfirmed, Event,
    GoogleAccountLinked, NameChanged, Number, PasswordHashedAgain, PasswordSet, RoleAdded,
    RoleRemoved,
};
use cucumber::{given, when};

use super::{
    A_BETTER_HASH, A_KEY_HASH, A_KEY_ID, A_NAME, A_NEW_PASSWORD_HASH, A_PASSWORD_HASH,
    A_SECOND_KEY_HASH, A_SECOND_KEY_ID, AN_IMPORTED_HASH, Accounts, THE_ADMINISTRATOR,
    address_hash_of, role_named,
};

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
