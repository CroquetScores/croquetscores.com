//! The steps of `sport.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/sport.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::sport::{Sport, SportCode};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_unshown, expect_made};

type Made = Result<Sport, ValidationError<SportCode>>;

/// The sport the scenario made, and the one it is compared with, or why each was refused.
#[derive(Debug, Default, World)]
struct Sports {
    made: Option<Made>,
    other: Option<Made>,
}

impl Sports {
    /// What became of the sport the scenario made.
    ///
    /// # Panics
    ///
    /// Where no sport was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no sport was made")
    }

    /// The sport the scenario made.
    ///
    /// # Panics
    ///
    /// Where no sport was made, or it was refused.
    fn sport(&self) -> Sport {
        *expect_made(self.made())
    }

    /// The sport the one made is compared with.
    ///
    /// # Panics
    ///
    /// Where nothing was compared, or the sport it was compared with was refused.
    fn other(&self) -> Sport {
        *expect_made(self.other.as_ref().expect("nothing was compared"))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the sport {string}")]
#[when(expr = "the sport {string} is made")]
fn the_sport_is_made(world: &mut Sports, code: String) {
    world.made = Some(Sport::from_str(&code));
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with the sport {string}")]
fn it_is_compared_with(world: &mut Sports, code: String) {
    world.other = Some(Sport::from_str(&code));
}

/// Checks the name of the sport made.
///
/// # Panics
///
/// Where the sport's name is not `name`, or no sport was made, or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sport's name is {string}")]
fn the_sports_name_is(world: &mut Sports, name: String) {
    assert_eq!(world.sport().name(), name);
}

/// Checks that the two sports are the same.
///
/// # Panics
///
/// Where they are different sports, or either was not made or was refused.
#[then("they are the same sport")]
fn they_are_the_same(world: &mut Sports) {
    assert_eq!(world.sport(), world.other());
}

/// Checks that the two sports are different.
///
/// # Panics
///
/// Where they are the same sport, or either was not made or was refused.
#[then("they are different sports")]
fn they_are_different(world: &mut Sports) {
    assert_ne!(world.sport(), world.other());
}

/// Checks whether the sport made has world rankings.
///
/// # Panics
///
/// Where the sport has world rankings and the scenario says it does not, or the other way about; or
/// where no sport was made, or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the sport (has|does not have) world rankings$")]
fn the_sport_has_world_rankings(world: &mut Sports, has: String) {
    assert_eq!(world.sport().has_world_rankings(), has == "has");
}

/// Checks whether the sport made counts towards the world rankings.
///
/// # Panics
///
/// Where the sport counts towards the world rankings and the scenario says it does not, or the
/// other way about; or where no sport was made, or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the sport (counts|does not count) towards the world rankings$")]
fn the_sport_counts_towards_the_world_rankings(world: &mut Sports, counts: String) {
    assert_eq!(
        world.sport().counts_towards_world_rankings(),
        counts == "counts"
    );
}

/// Checks how many hoops the sport made is usually played to.
///
/// # Panics
///
/// Where the sport is usually played to some other number of hoops than `hoops`, or no sport was
/// made, or it was refused.
#[then(expr = "the sport is usually played to {int} hoops")]
fn the_sport_is_usually_played_to_hoops(world: &mut Sports, hoops: u32) {
    assert_eq!(world.sport().usual_maximum_hoops(), hoops);
}

/// Checks that the sport was made.
///
/// # Panics
///
/// Where no sport was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Sports) {
    expect_made(world.made());
}

/// Checks that the sport was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no sport was made, it was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Sports, code: String) {
    assert_refused_for_unshown(world.made.as_ref().expect("nothing was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Sports::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/sport.feature"
    )));
}
