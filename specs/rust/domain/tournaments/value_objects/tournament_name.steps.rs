//! The steps of `tournament_name.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_name.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::tournament_name::{
    TournamentName, TournamentNameCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<TournamentName, ValidationError<TournamentNameCode>>;

/// The tournament name the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct TournamentNames {
    made: Option<Made>,
}

impl TournamentNames {
    /// What became of the tournament name the scenario made.
    ///
    /// # Panics
    ///
    /// Where no tournament name was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no tournament name was made")
    }
}

// A capital first and then lower case, since a name all in one case is refused, and
// these scenarios are about the length.
/// A name `length` characters long: `capital`, and then `rest` for each character after it.
fn name_of(length: usize, capital: &str, rest: &str) -> String {
    if length == 0 {
        String::new()
    } else {
        format!("{capital}{}", rest.repeat(length - 1))
    }
}

/// Makes the tournament name `written`.
///
/// # Panics
///
/// Where `written` has something escaped in it that a scenario cannot write, as `unescape` says, or
/// the domain panics on making it, which `TournamentName::new` says never happens in practice.
#[when(expr = "the tournament name {string} is made")]
fn the_tournament_name_is_made(world: &mut TournamentNames, written: String) {
    world.made = Some(TournamentName::new(&unescape(&written)));
}

/// Makes a tournament name `length` characters long.
///
/// # Panics
///
/// Where the domain panics on making it, which `TournamentName::new` says never happens in
/// practice.
#[when(expr = "a tournament name of {int} characters is made")]
fn a_tournament_name_of_characters_is_made(world: &mut TournamentNames, length: usize) {
    world.made = Some(TournamentName::new(&name_of(length, "A", "a")));
}

/// Each accented letter written as the letter and then its accent, which is how some keyboards type
/// it.
///
/// # Panics
///
/// Where the domain panics on making it, which `TournamentName::new` says never happens in
/// practice.
#[when(
    expr = "a tournament name of {int} accented letters is made with each accent typed after its letter"
)]
fn a_tournament_name_of_accented_letters_is_made(world: &mut TournamentNames, length: usize) {
    world.made = Some(TournamentName::new(&name_of(
        length, "E\u{301}", "e\u{301}",
    )));
}

/// Makes a tournament name `length` characters long, with spaces before and after it.
///
/// # Panics
///
/// Where the domain panics on making it, which `TournamentName::new` says never happens in
/// practice.
#[when(expr = "a tournament name of {int} characters with spaces around it is made")]
fn a_tournament_name_with_spaces_around_it_is_made(world: &mut TournamentNames, length: usize) {
    world.made = Some(TournamentName::new(&format!(
        "  {}  ",
        name_of(length, "A", "a")
    )));
}

/// Checks how the tournament name made is written.
///
/// # Panics
///
/// Where the tournament name is not written `written`, or no tournament name was made, or it was
/// refused; or where `written` has something escaped in it that a scenario cannot write, as
/// `unescape` says.
#[then(expr = "the tournament name is written {string}")]
fn the_tournament_name_is_written(world: &mut TournamentNames, written: String) {
    match world.made() {
        Ok(name) => assert_eq!(name.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that the tournament name was made.
///
/// # Panics
///
/// Where no tournament name was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut TournamentNames) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

/// Checks that the tournament name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no tournament name was made, it was not refused, or it was refused for breaking another
/// rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut TournamentNames, code: String) {
    match world.made() {
        Ok(name) => panic!("it was made, as {name}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(TournamentNames::cucumber().fail_on_skipped().run_and_exit(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/domain/tournaments/value_objects/tournament_name.feature"
        ),
    ));
}
