//! The steps of `person_name.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/person_name.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::accounts::value_objects::person_name::{PersonName, PersonNameCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<PersonName, ValidationError<PersonNameCode>>;

/// The name the scenario made, or why making it was refused.
#[derive(Debug, Default, World)]
struct Names {
    made: Option<Made>,
}

impl Names {
    /// The name the scenario made, or why making it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario made no name.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no name was made")
    }

    /// The name the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no name, or making it was refused.
    fn name(&self) -> &PersonName {
        match self.made() {
            Ok(name) => name,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// Makes a person's name of `written`.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the name {string} is made")]
#[when(expr = "the name {string} is made")]
fn the_name_is_made(world: &mut Names, written: String) {
    world.made = Some(PersonName::new(&unescape(&written)));
}

// Each accent typed after its letter, which is how some keyboards type it.
/// Makes a person's name of `written`, with each accent in it typed after its letter.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says, or
/// it has no accent to type after its letter.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the name {string} is made with its accent typed after the letter")]
fn the_name_is_made_with_its_accent_typed_after_the_letter(world: &mut Names, written: String) {
    let typed: String = unescape(&written).nfd().collect();
    assert_ne!(typed, written, "{written} has no accent to type after");
    world.made = Some(PersonName::new(&typed));
}

#[when(expr = "a name of {int} characters is made")]
fn a_name_of_characters_is_made(world: &mut Names, length: usize) {
    world.made = Some(PersonName::new(&"a".repeat(length)));
}

#[when(expr = "a name of {int} accented letters is made with each accent typed after its letter")]
fn a_name_of_accented_letters_is_made(world: &mut Names, length: usize) {
    world.made = Some(PersonName::new(&"e\u{301}".repeat(length)));
}

#[when(expr = "a name of {int} characters with spaces around it is made")]
fn a_name_with_spaces_around_it_is_made(world: &mut Names, length: usize) {
    world.made = Some(PersonName::new(&format!("  {}  ", "a".repeat(length))));
}

/// Checks that the name made is written `written`.
///
/// # Panics
///
/// Where no name was made, or making it was refused, or it is written otherwise, or `written` has a
/// backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name is written {string}")]
fn the_name_is_written(world: &mut Names, written: String) {
    assert_eq!(world.name().as_str(), unescape(&written));
}

/// Checks that making the name was not refused.
///
/// # Panics
///
/// Where no name was made, or making it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Names) {
    let _ = world.name();
}

/// Checks that making the name was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no name was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Names, code: String) {
    match world.made() {
        Ok(name) => panic!("it was made, as {name}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Names::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/value_objects/person_name.feature"
    )));
}
