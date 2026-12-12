//! The steps of `best_of.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/best_of.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::best_of::{BestOf, BestOfCode};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_debug, expect_made};

type Made = Result<BestOf, ValidationError<BestOfCode>>;

/// The best-of the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct BestOfs {
    made: Option<Made>,
}

impl BestOfs {
    /// The best-of the scenario made.
    ///
    /// # Panics
    ///
    /// Where no best-of was made, or it was refused.
    fn best_of(&self) -> BestOf {
        *expect_made(self.made.as_ref().expect("no best-of was made"))
    }
}

#[given(expr = "a best-of of {float}")]
#[when(expr = "a best-of of {float} is made")]
fn a_best_of_is_made(world: &mut BestOfs, games: f64) {
    world.made = Some(BestOf::new(games));
}

/// Checks that the best-of is of `games` games.
///
/// # Panics
///
/// Where it is of another number of games, or, as `best_of` says, no best-of was made or it was
/// refused.
#[allow(
    clippy::cast_precision_loss,
    reason = "a best-of is a small count of games, which a float holds exactly"
)]
#[then(expr = "the best-of is {float}")]
fn the_best_of_is(world: &mut BestOfs, games: f64) {
    assert_eq!(world.best_of().count() as f64, games);
}

/// Checks that the best-of is of an odd number of games.
///
/// # Panics
///
/// Where it is of an even number, or, as `best_of` says, no best-of was made or it was refused.
#[then("the best-of is odd")]
fn the_best_of_is_odd(world: &mut BestOfs) {
    assert!(world.best_of().is_odd());
}

/// Checks that the best-of is not of an odd number of games.
///
/// # Panics
///
/// Where it is of an odd number, or, as `best_of` says, no best-of was made or it was refused.
#[then("the best-of is not odd")]
fn the_best_of_is_not_odd(world: &mut BestOfs) {
    assert!(!world.best_of().is_odd());
}

/// Checks that making the best-of was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no best-of was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut BestOfs, code: String) {
    assert_refused_for_debug(world.made.as_ref().expect("no best-of was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(BestOfs::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/best_of.feature"
    )));
}
