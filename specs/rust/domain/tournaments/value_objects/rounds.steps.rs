//! The steps of `rounds.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/rounds.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::rounds::{Rounds, RoundsCode};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_debug, expect_made};

type Made = Result<Rounds, ValidationError<RoundsCode>>;

/// The number of rounds the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct RoundCounts {
    made: Option<Made>,
}

#[given(expr = "a number of rounds of {float} is made")]
#[when(expr = "a number of rounds of {float} is made")]
fn it_is_made(world: &mut RoundCounts, number: f64) {
    world.made = Some(Rounds::new(number));
}

/// Checks that the number of rounds made is `number`.
///
/// # Panics
///
/// Where nothing was made, the number was refused, or the number of rounds is not `number`.
#[allow(
    clippy::cast_precision_loss,
    reason = "a number of rounds is a small count, which a float holds exactly"
)]
#[then(expr = "the number of rounds is {float}")]
fn it_is(world: &mut RoundCounts, number: f64) {
    let made = expect_made(world.made.as_ref().expect("nothing was made"));
    assert_eq!(made.count() as f64, number);
}

/// Checks that the number of rounds was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, the number was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut RoundCounts, code: String) {
    assert_refused_for_debug(world.made.as_ref().expect("nothing was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        RoundCounts::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/rounds.feature"
            )),
    );
}
