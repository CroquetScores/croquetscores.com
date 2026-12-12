// The steps of scoring_fraction.feature, carried out against
// rust/crates/domain/src/tournaments/competition/value_objects/scoring_fraction.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::{
    ScoringFraction, ScoringFractionCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

type Made = Result<ScoringFraction, ValidationError<ScoringFractionCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    read: Option<Option<ScoringFraction>>,
}

impl Worlds {
    fn fraction(&self) -> &ScoringFraction {
        match self
            .made
            .as_ref()
            .expect("no scoring fraction was worked out")
        {
            Ok(fraction) => fraction,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    fn read(&self) -> &ScoringFraction {
        self.read
            .as_ref()
            .expect("nothing was read")
            .as_ref()
            .expect("nothing was read from it")
    }
}

#[when(expr = "the scoring fraction of {float} hoops with a target of {float} is worked out")]
fn the_scoring_fraction_is_worked_out(world: &mut Worlds, hoops: f64, target: f64) {
    world.made = Some(ScoringFraction::new(hoops, target, false));
}

#[when(
    expr = "the scoring fraction of {float} hoops with a target of {float} declared the winner is worked out"
)]
fn the_scoring_fraction_declared_the_winner_is_worked_out(
    world: &mut Worlds,
    hoops: f64,
    target: f64,
) {
    world.made = Some(ScoringFraction::new(hoops, target, true));
}

#[when(expr = "{string} is read as a scoring fraction")]
fn is_read_as_a_scoring_fraction(world: &mut Worlds, written: String) {
    world.read = Some(ScoringFraction::from_str(&written).ok());
}

#[then(expr = "the percentage is {float}")]
fn the_percentage_is(world: &mut Worlds, percentage: f64) {
    assert_eq!(world.fraction().percentage(), percentage);
}

#[then(expr = "the scoring fraction is written {string}")]
fn the_scoring_fraction_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.fraction().to_string(), written);
}

#[then(expr = "the scoring fraction has {int} hoops")]
fn the_scoring_fraction_has_hoops(world: &mut Worlds, hoops: u64) {
    assert_eq!(world.read().hoops(), hoops);
}

#[then(expr = "its target is {int}")]
fn its_target_is(world: &mut Worlds, target: u64) {
    assert_eq!(world.read().target(), target);
}

#[then("it is declared the winner")]
fn it_is_declared_the_winner(world: &mut Worlds) {
    assert!(world.read().won());
}

#[then("it is not declared the winner")]
fn it_is_not_declared_the_winner(world: &mut Worlds) {
    assert!(!world.read().won());
}

#[then("nothing is read")]
fn nothing_is_read(world: &mut Worlds) {
    assert_eq!(world.read.as_ref().expect("nothing was read"), &None);
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world
        .made
        .as_ref()
        .expect("no scoring fraction was worked out")
    {
        Ok(fraction) => panic!("it was made, as {fraction}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/competition/value_objects/scoring_fraction.feature"
    )));
}
