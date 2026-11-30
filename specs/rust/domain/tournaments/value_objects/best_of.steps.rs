// The steps of best_of.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/best_of.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::best_of::{BestOf, BestOfCode};
use cucumber::{World, given, then, when};

type Made = Result<BestOf, ValidationError<BestOfCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

impl Worlds {
    fn best_of(&self) -> BestOf {
        match self.made.as_ref().expect("no best-of was made") {
            Ok(best_of) => *best_of,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[given(expr = "a best-of of {float}")]
#[when(expr = "a best-of of {float} is made")]
fn a_best_of_is_made(world: &mut Worlds, games: f64) {
    world.made = Some(BestOf::from(games));
}

#[then(expr = "the best-of is {float}")]
fn the_best_of_is(world: &mut Worlds, games: f64) {
    assert_eq!(world.best_of().count() as f64, games);
}

#[then("the best-of is odd")]
fn the_best_of_is_odd(world: &mut Worlds) {
    assert!(world.best_of().is_odd());
}

#[then("the best-of is not odd")]
fn the_best_of_is_not_odd(world: &mut Worlds) {
    assert!(!world.best_of().is_odd());
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no best-of was made") {
        Ok(best_of) => panic!("it was made, as {best_of:?}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/best_of.feature"
    )));
}
