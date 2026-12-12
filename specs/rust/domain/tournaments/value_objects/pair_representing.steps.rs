//! The steps of `pair_representing.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/pair_representing.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use croquetscores_domain::tournaments::value_objects::pair_representing::pair_representing;
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

/// What each player of the pair represents, and what the pair was made to represent.
#[derive(Debug, Default, World)]
struct Worlds {
    first: Option<String>,
    second: Option<String>,
    made: Option<Option<String>>,
}

/// Has the first player of the pair represent `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[given(expr = "the first represents {string}")]
fn the_first_represents(world: &mut Worlds, written: String) {
    world.first = Some(unescape(&written));
}

/// Has the second player of the pair represent `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[given(expr = "the second represents {string}")]
fn the_second_represents(world: &mut Worlds, written: String) {
    world.second = Some(unescape(&written));
}

#[given("the first represents nothing")]
fn the_first_represents_nothing(world: &mut Worlds) {
    world.first = None;
}

#[given("the second represents nothing")]
fn the_second_represents_nothing(world: &mut Worlds) {
    world.second = None;
}

#[when("what the pair represents is made")]
fn what_the_pair_represents_is_made(world: &mut Worlds) {
    world.made = Some(pair_representing(
        world.first.as_deref(),
        world.second.as_deref(),
    ));
}

/// Checks that the pair represents `written`.
///
/// # Panics
///
/// Where nothing was made, or the pair represents something else or nothing, or `written` has a
/// backslash the scenario cannot write, as `unescape` says.
#[then(expr = "the pair represents {string}")]
fn the_pair_represents(world: &mut Worlds, written: String) {
    let made = world.made.as_ref().expect("nothing was made");
    assert_eq!(made.as_deref(), Some(unescape(&written).as_str()));
}

/// Checks that the pair represents nothing.
///
/// # Panics
///
/// Where nothing was made, or the pair represents something.
#[then("the pair represents nothing")]
fn the_pair_represents_nothing(world: &mut Worlds) {
    assert_eq!(world.made.as_ref().expect("nothing was made"), &None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/pair_representing.feature"
    )));
}
