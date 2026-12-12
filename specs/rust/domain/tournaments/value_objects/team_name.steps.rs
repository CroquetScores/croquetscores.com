//! The steps of `team_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/team_name.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::team_name::{TeamName, TeamNameCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<TeamName, ValidationError<TeamNameCode>>;

/// The team name the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct TeamNames {
    made: Option<Made>,
}

impl TeamNames {
    /// What became of the team name the scenario made.
    ///
    /// # Panics
    ///
    /// Where no team name was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no team name was made")
    }
}

/// Makes the team name `written`.
///
/// # Panics
///
/// Where `written` has something escaped in it that a scenario cannot write, as `unescape` says.
#[when(expr = "the team name {string} is made")]
fn the_team_name_is_made(world: &mut TeamNames, written: String) {
    world.made = Some(TeamName::new(&unescape(&written)));
}

#[when(expr = "a team name of {int} characters is made")]
fn a_team_name_of_characters_is_made(world: &mut TeamNames, length: usize) {
    world.made = Some(TeamName::new(&"a".repeat(length)));
}

/// Each accented letter written as the letter and then its accent, which is how some keyboards type
/// it.
#[when(
    expr = "a team name of {int} accented letters is made with each accent typed after its letter"
)]
fn a_team_name_of_accented_letters_is_made(world: &mut TeamNames, length: usize) {
    world.made = Some(TeamName::new(&"e\u{301}".repeat(length)));
}

#[when(expr = "a team name of {int} characters with spaces around it is made")]
fn a_team_name_with_spaces_around_it_is_made(world: &mut TeamNames, length: usize) {
    world.made = Some(TeamName::new(&format!("  {}  ", "a".repeat(length))));
}

/// Checks how the team name made is written.
///
/// # Panics
///
/// Where the team name is not written `written`, or no team name was made, or it was refused; or
/// where `written` has something escaped in it that a scenario cannot write, as `unescape` says.
#[then(expr = "the team name is written {string}")]
fn the_team_name_is_written(world: &mut TeamNames, written: String) {
    match world.made() {
        Ok(name) => assert_eq!(name.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that the team name was made.
///
/// # Panics
///
/// Where no team name was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut TeamNames) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

/// Checks that the team name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no team name was made, it was not refused, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut TeamNames, code: String) {
    match world.made() {
        Ok(name) => panic!("it was made, as {name}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        TeamNames::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/team_name.feature"
            )),
    );
}
