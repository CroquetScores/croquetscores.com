// The steps of manager_note_description.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/manager_note_description.rs. Not a harness
// of cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::manager_note_description::{
    ManagerNoteDescription, ManagerNoteDescriptionCode,
};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Option<ManagerNoteDescription>, ValidationError<ManagerNoteDescriptionCode>>;

#[derive(Debug, Default, World)]
struct Descriptions {
    made: Option<Made>,
}

impl Descriptions {
    fn made(&self) -> &Made {
        self.made
            .as_ref()
            .expect("no manager note description was made")
    }
}

#[when(expr = "the manager note description {string} is made")]
fn the_manager_note_description_is_made(world: &mut Descriptions, written: String) {
    world.made = Some(ManagerNoteDescription::from(&unescape(&written)));
}

#[when(expr = "a manager note description of {int} characters is made")]
fn a_manager_note_description_of_characters_is_made(world: &mut Descriptions, length: usize) {
    world.made = Some(ManagerNoteDescription::from(&"a".repeat(length)));
}

// Each accented letter written as the letter and then its accent, which is how
// some keyboards type it.
#[when(
    expr = "a manager note description of {int} accented letters is made with each accent typed after its letter"
)]
fn a_manager_note_description_of_accented_letters_is_made(world: &mut Descriptions, length: usize) {
    world.made = Some(ManagerNoteDescription::from(&"e\u{301}".repeat(length)));
}

#[then(expr = "the manager note description is written {string}")]
fn the_manager_note_description_is_written(world: &mut Descriptions, written: String) {
    match world.made() {
        Ok(Some(description)) => assert_eq!(description.as_str(), unescape(&written)),
        Ok(None) => panic!("there is no description"),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("there is no manager note description")]
fn there_is_no_manager_note_description(world: &mut Descriptions) {
    match world.made() {
        Ok(None) => {}
        Ok(Some(description)) => panic!("there is a description, {description:?}"),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Descriptions) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Descriptions, code: String) {
    match world.made() {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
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
                "/../../../specs/rust/domain/tournaments/value-objects/manager_note_description.feature"
            )),
    );
}
