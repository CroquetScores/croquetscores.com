//! The steps of `manager_note_description.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/manager_note_description.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::manager_note_description::{
    ManagerNoteDescription, ManagerNoteDescriptionCode,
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
use value_objects_made::{assert_refused_for_unshown, expect_made};

type Made = Result<Option<ManagerNoteDescription>, ValidationError<ManagerNoteDescriptionCode>>;

/// The manager note description the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct Descriptions {
    made: Option<Made>,
}

impl Descriptions {
    /// The manager note description the scenario made, which is none where it was left blank, or
    /// why it was refused.
    ///
    /// # Panics
    ///
    /// Where no manager note description was made.
    fn made(&self) -> &Made {
        self.made
            .as_ref()
            .expect("no manager note description was made")
    }
}

/// Makes the manager note description `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the manager note description {string} is made")]
fn the_manager_note_description_is_made(world: &mut Descriptions, written: String) {
    world.made = Some(ManagerNoteDescription::new(&unescape(&written)));
}

#[when(expr = "a manager note description of {int} characters is made")]
fn a_manager_note_description_of_characters_is_made(world: &mut Descriptions, length: usize) {
    world.made = Some(ManagerNoteDescription::new(&"a".repeat(length)));
}

/// Each accented letter written as the letter and then its accent, which is how
/// some keyboards type it.
#[when(
    expr = "a manager note description of {int} accented letters is made with each accent typed after its letter"
)]
fn a_manager_note_description_of_accented_letters_is_made(world: &mut Descriptions, length: usize) {
    world.made = Some(ManagerNoteDescription::new(&"e\u{301}".repeat(length)));
}

/// Checks that the manager note description is written `written`.
///
/// # Panics
///
/// Where no manager note description was made, or it was refused or left blank, or it is written
/// otherwise, or `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note description is written {string}")]
fn the_manager_note_description_is_written(world: &mut Descriptions, written: String) {
    let description = expect_made(world.made())
        .as_ref()
        .expect("there is no description");
    assert_eq!(description.as_str(), unescape(&written));
}

/// Checks that the manager note description was left blank.
///
/// # Panics
///
/// Where no manager note description was made, or it was refused, or there is one.
#[then("there is no manager note description")]
fn there_is_no_manager_note_description(world: &mut Descriptions) {
    if let Some(description) = expect_made(world.made()) {
        panic!("there is a description, {description:?}");
    }
}

/// Checks that the manager note description was made.
///
/// # Panics
///
/// Where no manager note description was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Descriptions) {
    expect_made(world.made());
}

/// Checks that making the manager note description was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no manager note description was made, or it was made, or it was refused for breaking
/// another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Descriptions, code: String) {
    assert_refused_for_unshown(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Descriptions::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/manager_note_description.feature"
            )),
    );
}
