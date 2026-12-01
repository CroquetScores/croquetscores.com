// The steps of manager_note_title.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/manager_note_title.rs. Not a harness of
// cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::manager_note_title::{
    ManagerNoteTitle, ManagerNoteTitleCode,
};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<ManagerNoteTitle, ValidationError<ManagerNoteTitleCode>>;

#[derive(Debug, Default, World)]
struct Titles {
    made: Option<Made>,
}

impl Titles {
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no manager note title was made")
    }
}

#[when(expr = "the manager note title {string} is made")]
fn the_manager_note_title_is_made(world: &mut Titles, written: String) {
    world.made = Some(ManagerNoteTitle::from(&unescape(&written)));
}

#[when(expr = "a manager note title of {int} characters is made")]
fn a_manager_note_title_of_characters_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::from(&"a".repeat(length)));
}

// Each accented letter written as the letter and then its accent, which is how
// some keyboards type it.
#[when(
    expr = "a manager note title of {int} accented letters is made with each accent typed after its letter"
)]
fn a_manager_note_title_of_accented_letters_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::from(&"e\u{301}".repeat(length)));
}

#[when(expr = "a manager note title of {int} characters with spaces around it is made")]
fn a_manager_note_title_with_spaces_around_it_is_made(world: &mut Titles, length: usize) {
    world.made = Some(ManagerNoteTitle::from(&format!(
        "  {}  ",
        "a".repeat(length)
    )));
}

#[then(expr = "the manager note title is written {string}")]
fn the_manager_note_title_is_written(world: &mut Titles, written: String) {
    match world.made() {
        Ok(title) => assert_eq!(title.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Titles) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Titles, code: String) {
    match world.made() {
        Ok(title) => panic!("it was made, as {title}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Titles::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value-objects/manager_note_title.feature"
    )));
}
