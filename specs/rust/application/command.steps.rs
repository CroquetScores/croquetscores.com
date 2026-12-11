// The steps of command.feature, carried out against rust/crates/application/src/command.rs. Not a
// harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
// (AI.md section 1).
//
// The TypeScript feature's scenarios about a command given a plain date, or an account's id left as
// text, about one given no moment at all, and about changing who asked or when afterwards, are not
// here: a moment and an account's id are types, a stamp cannot be made without a moment, and a stamp
// has no way to change, so each is held by the compiler and there is nothing to make a scenario of.
#[path = "support/examples.rs"]
#[allow(dead_code)]
mod examples;

use std::str::FromStr;

use croquetscores_application::command::{Command, Stamp};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};
use examples::{ExampleCommand, ExampleRange};

#[derive(Debug, Default, World)]
struct Commands {
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    command: Option<ExampleCommand>,
}

impl Commands {
    fn command(&self) -> &ExampleCommand {
        self.command.as_ref().expect("No command was made.")
    }

    // Every scenario says when its command was asked for, since a command cannot be made without
    // a moment.
    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment was given.")
    }

    fn making(&mut self, stamp: Stamp) {
        self.command = Some(ExampleCommand::new(stamp, ExampleRange::default()));
    }
}

#[given(expr = "the account {string}")]
fn the_account(world: &mut Commands, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Commands, written: String) {
    // The feature writes a moment as the old site's tests do, without the milliseconds.
    let written = written.replace("Z", ".000Z");
    world.moment = Some(ReadOnlyDate::from_iso_string(&written).expect("a moment"));
}

// Asked for by the account the scenario named, or by nobody when it named none.
#[given(expr = "the example command is made")]
#[when(expr = "the example command is made")]
fn the_example_command_is_made(world: &mut Commands) {
    let stamp = Stamp::new(world.moment(), world.account.clone());
    world.making(stamp);
}

#[when(expr = "the example command is made without saying who asked for it")]
fn made_without_who(world: &mut Commands) {
    let stamp = Stamp::new(world.moment(), None);
    world.making(stamp);
}

#[then(expr = "it was asked for at {string}")]
fn asked_for_at(world: &mut Commands, moment: String) {
    assert_eq!(
        world.command().stamp().requested_at().to_iso_string(),
        moment
    );
}

#[then(expr = "it was asked for by {string}")]
fn asked_for_by(world: &mut Commands, account: String) {
    let by = world.command().stamp().requested_by().map(AccountId::value);
    assert_eq!(by, Some(account.as_str()));
}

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
