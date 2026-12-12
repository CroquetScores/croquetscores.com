//! The steps of `command.feature`, carried out against `rust/crates/application/src/command.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
//!
//! The TypeScript feature's scenarios about a command given a plain date, or an account's id left
//! as text, about one given no moment at all, and about changing who asked or when afterwards, are
//! not here: a moment and an account's id are types, a stamp cannot be made without a moment, and a
//! stamp has no way to change, so each is held by the compiler and there is nothing to make a
//! scenario of.
#![warn(clippy::pedantic)]
#[path = "support/examples.rs"]
#[allow(dead_code)]
mod examples;

use std::str::FromStr;

use croquetscores_application::command::{Command, Stamp};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};
use examples::{ExampleCommand, ExampleRange};

/// The world of `command.feature`: the account and moment a scenario names, and the command made.
#[derive(Debug, Default, World)]
struct Commands {
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    command: Option<ExampleCommand>,
}

impl Commands {
    /// The command the scenario made.
    ///
    /// # Panics
    ///
    /// Where no command has been made yet.
    fn command(&self) -> &ExampleCommand {
        self.command.as_ref().expect("No command was made.")
    }

    // Every scenario says when its command was asked for, since a command cannot be made without
    // a moment.
    /// The moment the scenario gave.
    ///
    /// # Panics
    ///
    /// Where the scenario gave no moment.
    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment was given.")
    }

    /// Makes the example command, stamped with `stamp`.
    fn making(&mut self, stamp: Stamp) {
        self.command = Some(ExampleCommand::new(stamp, ExampleRange::default()));
    }
}

/// Names the account the command is asked for by.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Commands, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

/// Names the moment the command is asked for at.
///
/// # Panics
///
/// Where `written` is not a moment.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Commands, written: String) {
    // The feature writes a moment as the old site's tests do, without the milliseconds.
    let written = written.replace('Z', ".000Z");
    world.moment = Some(ReadOnlyDate::from_iso_string(&written).expect("a moment"));
}

/// Makes the example command.
///
/// Asked for by the account the scenario named, or by nobody when it named none.
///
/// # Panics
///
/// Where the scenario gave no moment.
#[given(expr = "the example command is made")]
#[when(expr = "the example command is made")]
fn the_example_command_is_made(world: &mut Commands) {
    let stamp = Stamp::new(world.moment(), world.account.clone());
    world.making(stamp);
}

/// Makes the example command without saying who asked for it.
///
/// # Panics
///
/// Where the scenario gave no moment.
#[when(expr = "the example command is made without saying who asked for it")]
fn made_without_who(world: &mut Commands) {
    let stamp = Stamp::new(world.moment(), None);
    world.making(stamp);
}

/// Checks when the command was asked for.
///
/// # Panics
///
/// Where no command was made, or it was asked for at another moment than `moment`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it was asked for at {string}")]
fn asked_for_at(world: &mut Commands, moment: String) {
    assert_eq!(
        world.command().stamp().requested_at().to_iso_string(),
        moment
    );
}

/// Checks who asked for the command.
///
/// # Panics
///
/// Where no command was made, or it was asked for by another account than `account`, or by nobody.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it was asked for by {string}")]
fn asked_for_by(world: &mut Commands, account: String) {
    let by = world.command().stamp().requested_by().map(AccountId::value);
    assert_eq!(by, Some(account.as_str()));
}

/// Checks nobody is said to have asked for the command.
///
/// # Panics
///
/// Where no command was made, or it was asked for by an account.
#[then(expr = "it was asked for by nobody")]
fn asked_for_by_nobody(world: &mut Commands) {
    assert!(world.command().stamp().requested_by().is_none());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Commands::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/application/command.feature"
    )));
}
