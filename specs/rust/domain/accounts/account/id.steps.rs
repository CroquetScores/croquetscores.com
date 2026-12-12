//! The steps of `id.feature`, carried out against
//! `rust/crates/domain/src/accounts/account/id.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::id::IdError;
use cucumber::{World, then, when};

/// The id the scenario minted or read, or why reading it was refused.
#[derive(Debug, Default, World)]
struct Accounts {
    id: Option<AccountId>,
    refusal: Option<IdError>,
}

impl Accounts {
    /// The id the scenario minted or read.
    ///
    /// # Panics
    ///
    /// Where no id was minted or read.
    fn id(&self) -> &AccountId {
        self.id.as_ref().expect("there is no id")
    }
}

#[when("a new account id is minted")]
fn a_new_account_id_is_minted(world: &mut Accounts) {
    world.id = Some(AccountId::mint());
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "an account id is read from {string}")]
fn an_account_id_is_read_from(world: &mut Accounts, written: String) {
    match AccountId::from_str(&written) {
        Ok(id) => world.id = Some(id),
        Err(refusal) => world.refusal = Some(refusal),
    }
}

/// Checks that the id begins with `start`.
///
/// # Panics
///
/// Where no id was minted or read, or it does not begin with `start`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Accounts, start: String) {
    let id = world.id();
    assert!(id.value().starts_with(&start), "{id}");
}

/// Checks that the id is written as `written`.
///
/// # Panics
///
/// Where no id was minted or read, or it is written otherwise.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is written {string}")]
fn it_is_written(world: &mut Accounts, written: String) {
    assert_eq!(world.id().value(), written);
}

/// Checks that reading the id was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where reading the id was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Accounts, code: String) {
    let refusal = world.refusal.expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Accounts::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/account/id.feature"
    )));
}
