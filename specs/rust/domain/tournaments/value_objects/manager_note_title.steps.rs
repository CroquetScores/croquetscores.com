//! The steps of `manager_note_title.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/manager_note_title.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::manager_note_title::{
    ManagerNoteTitle, ManagerNoteTitleCode,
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
use value_objects_made::{assert_refused_for, expect_made};

type Made = Result<ManagerNoteTitle, ValidationError<ManagerNoteTitleCode>>;

/// The manager note title the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct Titles {
    made: Option<Made>,
}

impl Titles {
    /// The manager note title the scenario made, or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no manager note title was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no manager note title was made")
    }
}

/// Makes the manager note title `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says, or the domain
/// panics on making it, which `ManagerNoteTitle::new` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the manager note title {string} is made")]
fn the_manager_note_title_is_made(world: &mut Titles, written: String) {
    world.made = Some(ManagerNoteTitle::new(&unescape(&written)));
}

/// Makes a manager note title of `length` characters.
///
/// # Panics
///
/// Where the domain panics on making it, which `ManagerNoteTitle::new` says never happens in
/// practice.
#[when(expr = "a manager note title of {int} characters is made")]
fn a_manager_note_title_of_characters_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::new(&"a".repeat(length)));
}

/// Each accented letter written as the letter and then its accent, which is how
/// some keyboards type it.
///
/// # Panics
///
/// Where the domain panics on making it, which `ManagerNoteTitle::new` says never happens in
/// practice.
#[when(
    expr = "a manager note title of {int} accented letters is made with each accent typed after its letter"
)]
fn a_manager_note_title_of_accented_letters_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::new(&"e\u{301}".repeat(length)));
}

/// Makes a manager note title of `length` characters with two spaces on either side.
///
/// # Panics
///
/// Where the domain panics on making it, which `ManagerNoteTitle::new` says never happens in
/// practice.
#[when(expr = "a manager note title of {int} characters with spaces around it is made")]
fn a_manager_note_title_with_spaces_around_it_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::new(&format!(
        "  {}  ",
        "a".repeat(length)
    )));
}

/// Checks that the manager note title is written `written`.
///
/// # Panics
///
/// Where no manager note title was made, or it was refused, or it is written otherwise, or
/// `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note title is written {string}")]
fn the_manager_note_title_is_written(world: &mut Titles, written: String) {
    assert_eq!(expect_made(world.made()).as_str(), unescape(&written));
}

/// Checks that the manager note title was made.
///
/// # Panics
///
/// Where no manager note title was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Titles) {
    expect_made(world.made());
}

/// Checks that making the manager note title was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no manager note title was made, or it was made, or it was refused for breaking another
/// rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Titles, code: String) {
    assert_refused_for(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Titles::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/manager_note_title.feature"
    )));
}
