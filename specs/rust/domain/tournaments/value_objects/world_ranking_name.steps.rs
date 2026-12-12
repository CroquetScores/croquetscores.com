//! The steps of `world_ranking_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/world_ranking_name.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use croquetscores_domain::tournaments::value_objects::world_ranking_name::{
    WorldRankingName, WorldRankingNameCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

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
#[then(expr = "the world ranking name is written {string}")]
fn the_world_ranking_name_is_written(world: &mut WorldRankingNames, written: String) {
    match world.made() {
        Ok(Some(name)) => assert_eq!(name.as_str(), unescape(&written)),
        Ok(None) => panic!("there is no world ranking name"),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that what was made was no world ranking name.
///
/// # Panics
///
/// Where a world ranking name was made, or nothing was made, or it was refused.
#[then("there is no world ranking name")]
fn there_is_no_world_ranking_name(world: &mut WorldRankingNames) {
    match world.made() {
        Ok(None) => {}
        Ok(Some(name)) => panic!("there is one, {name}"),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that the world ranking name was not refused.
///
/// # Panics
///
/// Where nothing was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut WorldRankingNames) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

/// Checks that the world ranking name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, it was not refused, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut WorldRankingNames, code: String) {
    match world.made() {
        Ok(name) => panic!("it was made, as {name:?}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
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
