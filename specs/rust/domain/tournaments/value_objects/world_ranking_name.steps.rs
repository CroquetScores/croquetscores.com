//! The steps of `world_ranking_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/world_ranking_name.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::world_ranking_name::{
    WorldRankingName, WorldRankingNameCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_debug, expect_made};

type Made = Result<Option<WorldRankingName>, ValidationError<WorldRankingNameCode>>;

/// The world ranking name the scenario made, if any, or why it was refused.
#[derive(Debug, Default, World)]
struct WorldRankingNames {
    made: Option<Made>,
}

impl WorldRankingNames {
    /// What became of the world ranking name the scenario made.
    ///
    /// # Panics
    ///
    /// Where no world ranking name was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no world ranking name was made")
    }
}

/// Makes the world ranking name `written`.
///
/// # Panics
///
/// Where `written` has something escaped in it that a scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the world ranking name {string} is made")]
fn the_world_ranking_name_is_made(world: &mut WorldRankingNames, written: String) {
    world.made = Some(WorldRankingName::new(&unescape(&written)));
}

#[when(expr = "a world ranking name of {int} characters is made")]
fn a_world_ranking_name_of_characters_is_made(world: &mut WorldRankingNames, length: usize) {
    world.made = Some(WorldRankingName::new(&"a".repeat(length)));
}

/// Each accented letter written as the letter and then its accent, which is how some keyboards type
/// it.
#[when(
    expr = "a world ranking name of {int} accented letters is made with each accent typed after its letter"
)]
fn a_world_ranking_name_of_accented_letters_is_made(world: &mut WorldRankingNames, length: usize) {
    world.made = Some(WorldRankingName::new(&"e\u{301}".repeat(length)));
}

#[when(expr = "a world ranking name of {int} characters with spaces around it is made")]
fn a_world_ranking_name_with_spaces_around_it_is_made(
    world: &mut WorldRankingNames,
    length: usize,
) {
    world.made = Some(WorldRankingName::new(&format!(
        "  {}  ",
        "a".repeat(length)
    )));
}

/// Checks how the world ranking name made is written.
///
/// # Panics
///
/// Where the world ranking name is not written `written`, or there is no world ranking name, or
/// none was made, or it was refused; or where `written` has something escaped in it that a scenario
/// cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking name is written {string}")]
fn the_world_ranking_name_is_written(world: &mut WorldRankingNames, written: String) {
    let name = expect_made(world.made())
        .as_ref()
        .expect("there is no world ranking name");
    assert_eq!(name.as_str(), unescape(&written));
}

/// Checks that what was made was no world ranking name.
///
/// # Panics
///
/// Where a world ranking name was made, or nothing was made, or it was refused.
#[then("there is no world ranking name")]
fn there_is_no_world_ranking_name(world: &mut WorldRankingNames) {
    if let Some(name) = expect_made(world.made()) {
        panic!("there is one, {name}");
    }
}

/// Checks that the world ranking name was not refused.
///
/// # Panics
///
/// Where nothing was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut WorldRankingNames) {
    expect_made(world.made());
}

/// Checks that the world ranking name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, it was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut WorldRankingNames, code: String) {
    assert_refused_for_debug(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        WorldRankingNames::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/world_ranking_name.feature"
            )),
    );
}
