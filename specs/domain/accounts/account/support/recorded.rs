//! The steps of the account's features about what it recorded.

use croquetscores_domain::events::{ApiKeyCreated, ApiKeyLimitsChanged, Event};
use cucumber::then;

use super::{A_KEY_ID, Accounts, THE_ADMINISTRATOR, role_named};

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
