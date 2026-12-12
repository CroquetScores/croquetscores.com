//! The steps of `competition_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/competition_name.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::competition_name::{
    CompetitionName, CompetitionNameCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for, expect_made};

type Made = Result<CompetitionName, ValidationError<CompetitionNameCode>>;

/// The competition name the scenario made or numbered, or why it was refused.
#[derive(Debug, Default, World)]
struct CompetitionNames {
    made: Option<Made>,
}

impl CompetitionNames {
    /// The competition name the scenario made, or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no competition name was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no competition name was made")
    }
}

/// Makes the competition name `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says, or the domain
/// panics on making it, which `CompetitionName::new` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the competition name {string}")]
#[when(expr = "the competition name {string} is made")]
fn the_competition_name_is_made(world: &mut CompetitionNames, written: String) {
    world.made = Some(CompetitionName::new(&unescape(&written)));
}

/// Makes a competition name of `length` characters.
///
/// # Panics
///
/// Where the domain panics on making it, which `CompetitionName::new` says never happens in
/// practice.
#[given(expr = "a competition name of {int} characters")]
#[when(expr = "a competition name of {int} characters is made")]
fn a_competition_name_of_characters_is_made(world: &mut CompetitionNames, length: usize) {
    world.made = Some(CompetitionName::new(&"a".repeat(length)));
}

/// Makes a competition name of `length` accented letters, each written as the letter and then its
/// accent, which is how some keyboards type it.
///
/// # Panics
///
/// Where the domain panics on making it, which `CompetitionName::new` says never happens in
/// practice.
#[given(
    expr = "a competition name of {int} accented letters with each accent typed after its letter"
)]
#[when(
    expr = "a competition name of {int} accented letters is made with each accent typed after its letter"
)]
fn a_competition_name_of_accented_letters_is_made(world: &mut CompetitionNames, length: usize) {
    world.made = Some(CompetitionName::new(&"e\u{301}".repeat(length)));
}

/// Makes a competition name of `length` characters with two spaces on either side.
///
/// # Panics
///
/// Where the domain panics on making it, which `CompetitionName::new` says never happens in
/// practice.
#[when(expr = "a competition name of {int} characters with spaces around it is made")]
fn a_competition_name_with_spaces_around_it_is_made(world: &mut CompetitionNames, length: usize) {
    world.made = Some(CompetitionName::new(&format!("  {}  ", "a".repeat(length))));
}

/// Checks that the competition name is written `written`.
///
/// # Panics
///
/// Where no competition name was made, or it was refused, or it is written otherwise, or `written`
/// has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition name is written {string}")]
fn the_competition_name_is_written(world: &mut CompetitionNames, written: String) {
    assert_eq!(expect_made(world.made()).as_str(), unescape(&written));
}

/// Makes a competition name of `length` characters whose character `place`, counting from one, is a
/// space: where the room for the number runs out, so that the cut falls just after a space.
///
/// # Panics
///
/// Where `place` is not between one and `length`, or the domain panics on making it, which
/// `CompetitionName::new` says never happens in practice.
#[given(expr = "a competition name of {int} characters with a space as character {int}")]
fn given_a_competition_name_with_a_space(
    world: &mut CompetitionNames,
    length: usize,
    place: usize,
) {
    let mut name: Vec<char> = "a".repeat(length).chars().collect();
    name[place - 1] = ' ';
    world.made = Some(CompetitionName::new(&name.into_iter().collect::<String>()));
}

/// Gives the competition name the number `number`.
///
/// # Panics
///
/// Where no competition name was made, or it was refused, or the domain panics on numbering it,
/// which `CompetitionName::numbered` says never happens in practice.
#[when(expr = "the competition name is given the number {int}")]
fn the_competition_name_is_given_the_number(world: &mut CompetitionNames, number: u32) {
    let name = world.made().as_ref().expect("a name to number");
    world.made = Some(name.numbered(number));
}

/// Checks that the competition name is `length` characters long.
///
/// # Panics
///
/// Where no competition name was made, or it was refused, or it is another length.
#[then(expr = "the competition name is {int} characters long")]
fn the_competition_name_is_characters_long(world: &mut CompetitionNames, length: usize) {
    let name = world.made().as_ref().expect("a name");
    assert_eq!(name.length(), length);
}

/// Checks that the competition name is written ending `ending`.
///
/// # Panics
///
/// Where no competition name was made, or it was refused, or it ends otherwise.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition name is written ending {string}")]
fn the_competition_name_is_written_ending(world: &mut CompetitionNames, ending: String) {
    let name = world.made().as_ref().expect("a name");
    assert!(name.as_str().ends_with(&ending), "{name}");
}

/// Checks that the competition name was made.
///
/// # Panics
///
/// Where no competition name was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut CompetitionNames) {
    expect_made(world.made());
}

/// Checks that making the competition name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no competition name was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut CompetitionNames, code: String) {
    assert_refused_for(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(CompetitionNames::cucumber().fail_on_skipped().run_and_exit(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/domain/tournaments/value_objects/competition_name.feature"
        ),
    ));
}
