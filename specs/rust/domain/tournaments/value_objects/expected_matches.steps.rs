//! The steps of `expected_matches.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/expected_matches.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use croquetscores_domain::tournaments::value_objects::expected_matches::{
    ExpectedMatches, ExpectedMatchesCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<ExpectedMatches, ValidationError<ExpectedMatchesCode>>;

/// The expected matches the scenario made, or why they were refused.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

#[given(expr = "the expected matches {float} are made")]
#[when(expr = "the expected matches {float} are made")]
fn it_is_made(world: &mut Worlds, number: f64) {
    world.made = Some(ExpectedMatches::new(number));
}

/// Checks that the expected matches are `number`.
///
/// # Panics
///
/// Where nothing was made, or the expected matches were refused, or they are another number.
#[then(expr = "the expected matches are {float}")]
fn it_is(world: &mut Worlds, number: f64) {
    match world.made.as_ref().expect("nothing was made") {
        Ok(made) => assert_eq!(made.count() as f64, number),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that making the expected matches was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, or the expected matches were made, or they were refused for breaking
/// another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("nothing was made") {
        Ok(made) => panic!("it was made, as {made:?}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/expected_matches.feature"
    )));
}
