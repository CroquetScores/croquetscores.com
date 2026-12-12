//! The steps of `scoring_fraction.feature`, carried out against
//! `rust/crates/domain/src/tournaments/competition/value_objects/scoring_fraction.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::{
    ScoringFraction, ScoringFractionCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../../support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;
use lookup::Lookup;

type Made = Result<ScoringFraction, ValidationError<ScoringFractionCode>>;

/// The scoring fraction worked out or what it was refused for, and the one read from what the
/// scenario wrote.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    read: Lookup<ScoringFraction>,
}

impl Worlds {
    /// The scoring fraction the scenario worked out.
    ///
    /// # Panics
    ///
    /// Where no scoring fraction has been worked out, or it was refused.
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

    /// The scoring fraction read from what the scenario wrote.
    ///
    /// # Panics
    ///
    /// Where nothing has been read as a scoring fraction, or nothing could be.
    fn read(&self) -> &ScoringFraction {
        self.read
            .expect_found("nothing was read", "nothing was read from it")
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

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "{string} is read as a scoring fraction")]
fn is_read_as_a_scoring_fraction(world: &mut Worlds, written: String) {
    world.read = ScoringFraction::from_str(&written).ok().into();
}

/// Checks the scoring fraction is `percentage` per cent.
///
/// # Panics
///
/// Where it is some other percentage, or no scoring fraction has been worked out, or it was
/// refused.
#[then(expr = "the percentage is {float}")]
fn the_percentage_is(world: &mut Worlds, percentage: f64) {
    // Compared exactly: a percentage is rounded to a whole number, which a float holds exactly.
    assert_eq!(world.fraction().percentage(), percentage);
}

/// Checks the scoring fraction is written `written`.
///
/// # Panics
///
/// Where it is written some other way, or no scoring fraction has been worked out, or it was
/// refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the scoring fraction is written {string}")]
fn the_scoring_fraction_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.fraction().to_string(), written);
}

/// Checks the scoring fraction read has `hoops` hoops.
///
/// # Panics
///
/// Where it has some other number, or nothing has been read as a scoring fraction, or nothing could
/// be.
#[then(expr = "the scoring fraction has {int} hoops")]
fn the_scoring_fraction_has_hoops(world: &mut Worlds, hoops: u64) {
    assert_eq!(world.read().hoops(), hoops);
}

/// Checks the scoring fraction read has a target of `target`.
///
/// # Panics
///
/// Where it has some other target, or nothing has been read as a scoring fraction, or nothing could
/// be.
#[then(expr = "its target is {int}")]
fn its_target_is(world: &mut Worlds, target: u64) {
    assert_eq!(world.read().target(), target);
}

/// Checks the scoring fraction read is declared the winner.
///
/// # Panics
///
/// Where it is not, or nothing has been read as a scoring fraction, or nothing could be.
#[then("it is declared the winner")]
fn it_is_declared_the_winner(world: &mut Worlds) {
    assert!(world.read().won());
}

/// Checks the scoring fraction read is not declared the winner.
///
/// # Panics
///
/// Where it is, or nothing has been read as a scoring fraction, or nothing could be.
#[then("it is not declared the winner")]
fn it_is_not_declared_the_winner(world: &mut Worlds) {
    assert!(!world.read().won());
}

/// Checks nothing could be read as a scoring fraction.
///
/// # Panics
///
/// Where something was, or nothing has been read.
#[then("nothing is read")]
fn nothing_is_read(world: &mut Worlds) {
    assert_eq!(world.read.expect_looked_for("nothing was read"), None);
}

/// Checks working out the scoring fraction was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was worked out, or was refused for breaking another rule, or no scoring fraction has
/// been worked out.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
