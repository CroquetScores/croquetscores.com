//! The steps of `expected_matches.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/expected_matches.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::expected_matches::{
    ExpectedMatches, ExpectedMatchesCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_debug, expect_made};

type Made = Result<ExpectedMatches, ValidationError<ExpectedMatchesCode>>;

/// The expected matches the scenario made, or why they were refused.
#[derive(Debug, Default, World)]
struct ExpectedMatchCounts {
    made: Option<Made>,
}

#[given(expr = "the expected matches {float} are made")]
#[when(expr = "the expected matches {float} are made")]
fn it_is_made(world: &mut ExpectedMatchCounts, number: f64) {
    world.made = Some(ExpectedMatches::new(number));
}

/// Checks that the expected matches are `number`.
///
/// # Panics
///
/// Where nothing was made, or the expected matches were refused, or they are another number.
#[allow(
    clippy::cast_precision_loss,
    reason = "the expected matches are a small count, which a float holds exactly"
)]
#[then(expr = "the expected matches are {float}")]
fn it_is(world: &mut ExpectedMatchCounts, number: f64) {
    let made = expect_made(world.made.as_ref().expect("nothing was made"));
    assert_eq!(made.count() as f64, number);
}

/// Checks that making the expected matches was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, or the expected matches were made, or they were refused for breaking
/// another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut ExpectedMatchCounts, code: String) {
    assert_refused_for_debug(world.made.as_ref().expect("nothing was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        ExpectedMatchCounts::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/expected_matches.feature"
            )),
    );
}
