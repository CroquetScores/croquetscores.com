// The steps of team_short_name.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/team_short_name.rs. Not a harness of
// cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::team_short_name::{
    TeamShortName, TeamShortNameCode,
};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<TeamShortName, ValidationError<TeamShortNameCode>>;

#[derive(Debug, Default, World)]
struct TeamShortNames {
    made: Option<Made>,
}

impl TeamShortNames {
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no team short name was made")
    }
}

#[when(expr = "the team short name {string} is made")]
fn the_team_short_name_is_made(world: &mut TeamShortNames, written: String) {
    world.made = Some(TeamShortName::from(&unescape(&written)));
}

#[when(expr = "a team short name of {int} characters is made")]
fn a_team_short_name_of_characters_is_made(world: &mut TeamShortNames, length: usize) {
    world.made = Some(TeamShortName::from(&"a".repeat(length)));
}

// Each accented letter written as the letter and then its accent, which is how
// some keyboards type it.
#[when(
    expr = "a team short name of {int} accented letters is made with each accent typed after its letter"
)]
fn a_team_short_name_of_accented_letters_is_made(world: &mut TeamShortNames, length: usize) {
    world.made = Some(TeamShortName::from(&"e\u{301}".repeat(length)));
}

#[when(expr = "a team short name of {int} characters with spaces around it is made")]
fn a_team_short_name_with_spaces_around_it_is_made(world: &mut TeamShortNames, length: usize) {
    world.made = Some(TeamShortName::from(&format!("  {}  ", "a".repeat(length))));
}

#[then(expr = "the team short name is written {string}")]
fn the_team_short_name_is_written(world: &mut TeamShortNames, written: String) {
    match world.made() {
        Ok(name) => assert_eq!(name.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut TeamShortNames) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut TeamShortNames, code: String) {
    match world.made() {
        Ok(name) => panic!("it was made, as {name}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(TeamShortNames::cucumber().fail_on_skipped().run_and_exit(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/domain/tournaments/value-objects/team_short_name.feature"
        ),
    ));
}
