//! The steps of `manager_note/id.feature`, carried out against
//! `rust/crates/domain/src/tournaments/manager_note/id.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::id::IdError;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use cucumber::{World, given, then, when};

/// The id a scenario mints or reads, the refusal of one it could not read, and what it was
/// written down as.
#[derive(Debug, Default, World)]
struct Ids {
    id: Option<ManagerNoteId>,
    refusal: Option<IdError>,
    written: Option<String>,
}

impl Ids {
    /// The id the scenario minted or read.
    ///
    /// # Panics
    ///
    /// Where the scenario minted no id and read none, or reading it was refused.
    fn id(&self) -> &ManagerNoteId {
        self.id.as_ref().expect("there is no id")
    }
}

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Names the kind of id the scenario is about.
#[given("the manager note kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

#[when("a new id is minted")]
fn a_new_id_is_minted(world: &mut Ids) {
    world.id = Some(ManagerNoteId::mint());
}

#[when(expr = "an id is read from {string}")]
fn an_id_is_read_from(world: &mut Ids, written: String) {
    match ManagerNoteId::from_str(&written) {
        Ok(id) => world.id = Some(id),
        Err(refusal) => world.refusal = Some(refusal),
    }
}

/// Writes the id down.
///
/// # Panics
///
/// As `Ids::id` does: where the scenario minted no id and read none, or reading it was refused.
#[when("it is written down")]
fn it_is_written_down(world: &mut Ids) {
    world.written = Some(world.id().to_string());
}

/// Checks the id begins with `start`.
///
/// # Panics
///
/// Where the id does not begin with `start`, or, as `Ids::id` does, the scenario has no id.
#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Ids, start: String) {
    assert!(world.id().value().starts_with(&start), "{}", world.id());
}

/// Checks what the id was written down as.
///
/// # Panics
///
/// Where the id was not written down, or what it was written down as is not `written`.
#[then(expr = "what was written is {string}")]
fn what_was_written_is(world: &mut Ids, written: String) {
    assert_eq!(world.written.as_deref(), Some(written.as_str()));
}

/// Checks reading the id was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where reading the id was not refused, or was refused for breaking a rule other than `code`.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Ids, code: String) {
    let refusal = world.refusal.expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Ids::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/manager_note/id.feature"
    )));
}
