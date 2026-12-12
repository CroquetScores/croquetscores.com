//! The steps of `pair_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/pair_name.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::pair_name::{pair_members, pair_name};
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../../support/lookup.rs"]
#[allow(
    dead_code,
    reason = "the players read back are checked with `expect_found` and `expect_looked_for` alone"
)]
mod lookup;
use lookup::Lookup;

/// The names the scenario gave a pair, the name made of them, and the players read back from it.
#[derive(Debug, Default, World)]
struct PairNames {
    first: Option<String>,
    second: Option<String>,
    called: Option<String>,
    named: Option<String>,
    /// The two players the pair's name was read back as: not read back yet, read back as no
    /// pair's, or these two.
    members: Lookup<(String, String)>,
}

impl PairNames {
    /// The two players the pair's name was read back as.
    ///
    /// # Panics
    ///
    /// Where the pair was not read back, or its name is not a pair's.
    fn members(&self) -> &(String, String) {
        self.members
            .expect_found("the pair was not read back", "the name is not a pair's")
    }
}

/// Gives the first player of the pair the name `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the first name {string}")]
fn the_first_name(world: &mut PairNames, written: String) {
    world.first = Some(unescape(&written));
}

/// Gives the second player of the pair the name `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the second name {string}")]
fn the_second_name(world: &mut PairNames, written: String) {
    world.second = Some(unescape(&written));
}

/// Names the pair from the names of its two players.
///
/// # Panics
///
/// Where the first or the second player has not been given a name.
#[when("the pair is named")]
fn the_pair_is_named(world: &mut PairNames) {
    let first = world.first.as_deref().expect("no first name");
    let second = world.second.as_deref().expect("no second name");
    world.named = Some(pair_name(first, second));
}

/// Checks that the pair is called `written`.
///
/// # Panics
///
/// Where the pair was not named, or is called otherwise, or `written` has a backslash the scenario
/// cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pair is called {string}")]
fn the_pair_is_called(world: &mut PairNames, written: String) {
    assert_eq!(world.named.as_deref(), Some(unescape(&written).as_str()));
}

/// Gives the pair the name `written`, to be read back.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the pair called {string}")]
fn the_pair_called(world: &mut PairNames, written: String) {
    world.called = Some(unescape(&written));
}

/// Reads back the two players of the pair from its name.
///
/// # Panics
///
/// Where the pair was not given a name.
#[when("the pair is read back")]
fn the_pair_is_read_back(world: &mut PairNames) {
    world.members = Lookup::from(pair_members(
        world.called.as_deref().expect("no pair was named"),
    ));
}

/// Checks that the first player of the pair is `written`.
///
/// # Panics
///
/// Where the first player is another, or `written` has a backslash the scenario cannot write, as
/// `unescape` says, or, as `members` says, the pair was not read back or its name is not a pair's.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player of the pair is {string}")]
fn the_first_player_of_the_pair_is(world: &mut PairNames, written: String) {
    assert_eq!(world.members().0, unescape(&written));
}

/// Checks that the second player of the pair is `written`.
///
/// # Panics
///
/// Where the second player is another, or `written` has a backslash the scenario cannot write, as
/// `unescape` says, or, as `members` says, the pair was not read back or its name is not a pair's.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second player of the pair is {string}")]
fn the_second_player_of_the_pair_is(world: &mut PairNames, written: String) {
    assert_eq!(world.members().1, unescape(&written));
}

/// Checks that the name read back is not a pair's.
///
/// # Panics
///
/// Where the pair was not read back, or two players were read back from its name.
#[then("the name is not a pair's")]
fn the_name_is_not_a_pairs(world: &mut PairNames) {
    assert_eq!(
        world
            .members
            .expect_looked_for("the pair was not read back"),
        None
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        PairNames::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/pair_name.feature"
            )),
    );
}
