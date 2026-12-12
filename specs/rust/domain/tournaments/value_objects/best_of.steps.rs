//! The steps of `best_of.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/best_of.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::best_of::{BestOf, BestOfCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<BestOf, ValidationError<BestOfCode>>;

/// The best-of the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

impl Worlds {
    /// The best-of the scenario made.
    ///
    /// # Panics
    ///
    /// Where no best-of was made, or it was refused.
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
    world.made = Some(BestOf::new(games));
}

/// Checks that the best-of is of `games` games.
///
/// # Panics
///
/// Where it is of another number of games, or, as `best_of` says, no best-of was made or it was
/// refused.
#[then(expr = "the best-of is {float}")]
fn the_best_of_is(world: &mut Worlds, games: f64) {
    assert_eq!(world.best_of().count() as f64, games);
}

/// Checks that the best-of is of an odd number of games.
///
/// # Panics
///
/// Where it is of an even number, or, as `best_of` says, no best-of was made or it was refused.
#[then("the best-of is odd")]
fn the_best_of_is_odd(world: &mut Worlds) {
    assert!(world.best_of().is_odd());
}

/// Checks that the best-of is not of an odd number of games.
///
/// # Panics
///
/// Where it is of an odd number, or, as `best_of` says, no best-of was made or it was refused.
#[then("the best-of is not odd")]
fn the_best_of_is_not_odd(world: &mut Worlds) {
    assert!(!world.best_of().is_odd());
}

/// Checks that making the best-of was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no best-of was made, or it was made, or it was refused for breaking another rule.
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
