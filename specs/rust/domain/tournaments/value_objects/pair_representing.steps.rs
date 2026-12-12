//! The steps of `pair_representing.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/pair_representing.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::pair_representing::pair_representing;
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

/// What a pair was made to represent. Representing nothing is something the pair can be made to
/// do, so it is told apart from the pair not having been made.
#[derive(Debug, Default)]
enum Made {
    /// Nothing has been made yet.
    #[default]
    Unmade,
    /// It was made, and represents nothing.
    Nothing,
    /// It was made, and represents this.
    Represents(String),
}

impl From<Option<String>> for Made {
    /// What a pair made to represent `represented` represents.
    fn from(represented: Option<String>) -> Self {
        represented.map_or(Self::Nothing, Self::Represents)
    }
}

/// What each player of the pair represents, and what the pair was made to represent.
#[derive(Debug, Default, World)]
struct Representing {
    first: Option<String>,
    second: Option<String>,
    made: Made,
}

impl Representing {
    /// What the pair made represents, where it represents something.
    ///
    /// # Panics
    ///
    /// Where nothing was made.
    fn represented(&self) -> Option<&str> {
        match &self.made {
            Made::Unmade => panic!("nothing was made"),
            Made::Nothing => None,
            Made::Represents(represented) => Some(represented),
        }
    }
}

/// Has the first player of the pair represent `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the first represents {string}")]
fn the_first_represents(world: &mut Representing, written: String) {
    world.first = Some(unescape(&written));
}

/// Has the second player of the pair represent `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the second represents {string}")]
fn the_second_represents(world: &mut Representing, written: String) {
    world.second = Some(unescape(&written));
}

#[given("the first represents nothing")]
fn the_first_represents_nothing(world: &mut Representing) {
    world.first = None;
}

#[given("the second represents nothing")]
fn the_second_represents_nothing(world: &mut Representing) {
    world.second = None;
}

#[when("what the pair represents is made")]
fn what_the_pair_represents_is_made(world: &mut Representing) {
    world.made = Made::from(pair_representing(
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
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pair represents {string}")]
fn the_pair_represents(world: &mut Representing, written: String) {
    assert_eq!(world.represented(), Some(unescape(&written).as_str()));
}

/// Checks that the pair represents nothing.
///
/// # Panics
///
/// Where nothing was made, or the pair represents something.
#[then("the pair represents nothing")]
fn the_pair_represents_nothing(world: &mut Representing) {
    assert_eq!(world.represented(), None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Representing::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/pair_representing.feature"
            )),
    );
}
