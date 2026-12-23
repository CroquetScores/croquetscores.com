//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, about the kinds
//! of account event, and which of them hold nothing personal.

use croquetscores_domain::events::Kind;
use croquetscores_infrastructure::keys::account_event_sealing::PERSONAL;
use cucumber::{given, then, when};

use super::KeepingAccounts;

/// The kinds of account event that hold nothing personal: no name, no email address and no Google
/// account. A kind is added here only after reading what it holds, and one that holds something
/// personal is added to what forgetting rewrites, `PERSONAL` in `account_event_sealing.rs`,
/// instead.
const HOLDING_NOTHING_PERSONAL: &[&str] = &[
    "account-signed-in",
    "account-password-hashed-again",
    "account-password-set",
    "account-forgotten",
    "account-role-added",
    "account-role-removed",
    "account-api-key-revoked",
    "account-api-key-limits-changed",
];

/// A kind made up for the scenarios, which is only ever what a scenario says of it.
const A_KIND: &str = "account-example-happened";

#[given(expr = "a kind of account event the site knows")]
fn a_kind_the_site_knows(world: &mut KeepingAccounts) {
    world.known = vec![A_KIND.to_owned()];
    world.a_kind = Some(A_KIND.to_owned());
}

#[given(expr = "every kind of account event the site knows")]
fn every_kind(world: &mut KeepingAccounts) {
    world.known = Kind::ALL
        .iter()
        .map(|kind| kind.name())
        .filter(|name| name.starts_with("account-"))
        .map(str::to_owned)
        .collect();
    world.rewritten = PERSONAL
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    world.holding_nothing = HOLDING_NOTHING_PERSONAL
        .iter()
        .map(|kind| (*kind).to_owned())
        .collect();
}

/// Checks forgetting does not rewrite the kind of account event.
///
/// # Panics
///
/// Where no kind has been named, or forgetting rewrites it.
#[given(expr = "forgetting does not rewrite it")]
fn forgetting_does_not_rewrite_it(world: &mut KeepingAccounts) {
    assert!(
        !world
            .rewritten
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

/// Makes forgetting rewrite the kind of account event.
///
/// # Panics
///
/// Where no kind has been named.
#[given(expr = "forgetting rewrites it")]
fn forgetting_rewrites_it(world: &mut KeepingAccounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.rewritten.push(kind);
}

/// Checks the kind of account event is not said to hold nothing personal.
///
/// # Panics
///
/// Where no kind has been named, or it is said to hold nothing personal.
#[given(expr = "it is not said to hold nothing personal")]
fn not_said_to_hold_nothing(world: &mut KeepingAccounts) {
    assert!(
        !world
            .holding_nothing
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

/// Says the kind of account event holds nothing personal.
///
/// # Panics
///
/// Where no kind has been named.
#[given(expr = "it is said to hold nothing personal")]
fn said_to_hold_nothing(world: &mut KeepingAccounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.holding_nothing.push(kind);
}

#[when(expr = "the kinds of account event are checked")]
fn the_kinds_are_checked(world: &mut KeepingAccounts) {
    world.not_accounted_for = Some(
        world
            .known
            .iter()
            .filter(|kind| !world.rewritten.contains(kind) && !world.holding_nothing.contains(kind))
            .cloned()
            .collect(),
    );
}

/// Checks the kind made up for the scenarios is the only one named as not accounted for.
///
/// # Panics
///
/// Where the kinds have not been checked, or another set of kinds is named.
#[then(expr = "the kind is named as not accounted for")]
fn the_kind_is_named(world: &mut KeepingAccounts) {
    assert_eq!(world.not_accounted_for, Some(vec![A_KIND.to_owned()]));
}

/// Checks every kind of account event is accounted for.
///
/// # Panics
///
/// Where the kinds have not been checked, or a kind is named as not accounted for.
#[then(expr = "nothing is named as not accounted for")]
fn nothing_is_named(world: &mut KeepingAccounts) {
    assert_eq!(
        world.not_accounted_for,
        Some(Vec::new()),
        "A kind of account event is neither rewritten by forgetting nor said to hold nothing personal. Add it to PERSONAL in account_event_sealing.rs if it holds a name, an email address or a Google account, and to HOLDING_NOTHING_PERSONAL here if not."
    );
}
