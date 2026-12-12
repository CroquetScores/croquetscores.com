//! The steps of `tie_break.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tie_break.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::tie_break::{TieBreak, TieBreakCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<TieBreak, ValidationError<TieBreakCode>>;

/// The tie break the scenario made, and the one it is compared with, or why each was refused.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    other: Option<Made>,
}

impl Worlds {
    /// The tie break the scenario made.
    ///
    /// # Panics
    ///
    /// Where no tie break was made, or it was refused.
    fn made(&self) -> TieBreak {
        match self.made.as_ref().expect("no tie break was made") {
            Ok(made) => *made,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    /// The tie break the one made is compared with.
    ///
    /// # Panics
    ///
    /// Where nothing was compared, or the tie break it was compared with was refused.
    fn other(&self) -> TieBreak {
        match self.other.as_ref().expect("nothing was compared") {
            Ok(other) => *other,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[given(expr = "the tie break {string}")]
#[when(expr = "the tie break {string} is made")]
fn the_tie_break_is_made(world: &mut Worlds, code: String) {
    world.made = Some(TieBreak::from_str(&code));
}

#[when(expr = "it is compared with the tie break {string}")]
fn it_is_compared_with(world: &mut Worlds, code: String) {
    world.other = Some(TieBreak::from_str(&code));
}

#[when("the tie break a block goes by unless told otherwise is asked for")]
fn the_tie_break_unless_told(world: &mut Worlds) {
    world.made = Some(Ok(TieBreak::UNLESS_TOLD));
}

/// Checks the code of the tie break made.
///
/// # Panics
///
/// Where the tie break's code is not `code`, or no tie break was made, or it was refused.
#[then(expr = "the tie break's code is {string}")]
fn the_tie_breaks_code_is(world: &mut Worlds, code: String) {
    assert_eq!(world.made().code(), code);
}

/// Checks that the two tie breaks are the same.
///
/// # Panics
///
/// Where they are different tie breaks, or either was not made or was refused.
#[then("they are the same tie break")]
fn they_are_the_same(world: &mut Worlds) {
    assert_eq!(world.made(), world.other());
}

/// Checks that the two tie breaks are different.
///
/// # Panics
///
/// Where they are the same tie break, or either was not made or was refused.
#[then("they are different tie breaks")]
fn they_are_different(world: &mut Worlds) {
    assert_ne!(world.made(), world.other());
}

/// Checks that the tie break was made.
///
/// # Panics
///
/// Where no tie break was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.made();
}

/// Checks that the tie break was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no tie break was made, it was not refused, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match &world.made {
        Some(Ok(_)) => panic!("it was made"),
        Some(Err(refusal)) => assert_eq!(refusal.code().as_str(), code),
        None => panic!("nothing was made"),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tie_break.feature"
    )));
}
