//! The steps of `id.feature`, carried out against `rust/crates/domain/src/id.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use std::str::FromStr;

use croquetscores_domain::id::{Id, IdError, IdKind, is_plain_uuid, uuid_of};
use cucumber::{World, given, then, when};

/// The only kind there is here, which exists to exercise what every kind of id has in common.
#[derive(Debug)]
struct Example;

impl IdKind for Example {
    const KIND: &'static str = "example";
}

type ExampleId = Id<Example>;

/// The ids the scenario minted or read, and what came of reading and writing them.
#[derive(Debug, Default, World)]
struct Ids {
    id: Option<ExampleId>,
    another: Option<ExampleId>,
    refusal: Option<IdError>,
    written: Option<String>,
    taken: Option<String>,
}

impl Ids {
    /// The id the scenario minted or read first.
    ///
    /// # Panics
    ///
    /// Where the scenario has no id, having minted none and read none it could.
    fn id(&self) -> &ExampleId {
        self.id.as_ref().expect("there is no id")
    }

    // Takes what was read rather than what was written, so that what was written may be borrowed
    // from the world while it is read.
    /// The id `read` holds, keeping the refusal where reading it was refused.
    ///
    /// What refused an earlier reading is forgotten when this one succeeds, so that a step that
    /// asks whether the last reading was refused is not answered by one before it.
    fn kept(&mut self, read: Result<ExampleId, IdError>) -> Option<ExampleId> {
        match read {
            Ok(id) => {
                self.refusal = None;
                Some(id)
            }
            Err(refusal) => {
                self.refusal = Some(refusal);
                None
            }
        }
    }
}

// There is one kind, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Chooses the example kind of id, the only one there is.
#[given("the example kind of id")]
fn the_example_kind_of_id(_world: &mut Ids) {}

#[given("a new id")]
#[when("a new id is minted")]
fn a_new_id(world: &mut Ids) {
    world.id = Some(ExampleId::mint());
}

#[when("another new id is minted")]
fn another_new_id(world: &mut Ids) {
    world.another = Some(ExampleId::mint());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "an id is read from {string}")]
fn an_id_is_read_from(world: &mut Ids, written: String) {
    world.id = world.kept(ExampleId::from_str(&written));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "another id is read from {string}")]
fn another_id_is_read_from(world: &mut Ids, written: String) {
    world.another = world.kept(ExampleId::from_str(&written));
}

/// Reads another id from what the first was written down as.
///
/// # Panics
///
/// Where nothing was written down.
#[when("an id is read from what was written")]
fn an_id_is_read_from_what_was_written(world: &mut Ids) {
    let read = ExampleId::from_str(world.written.as_deref().expect("nothing was written"));
    world.another = world.kept(read);
}

/// Writes the id down.
///
/// # Panics
///
/// Where the scenario has no id, having minted none and read none it could.
#[when("it is written down")]
fn it_is_written_down(world: &mut Ids) {
    world.written = Some(world.id().to_string());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the uuid is taken from the writing {string}")]
fn the_uuid_is_taken_from_the_writing(world: &mut Ids, written: String) {
    world.taken = Some(uuid_of(&written).to_owned());
}

/// Checks how the id begins.
///
/// # Panics
///
/// Where the scenario has no id, or it does not begin with `start`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Ids, start: String) {
    assert!(world.id().value().starts_with(&start), "{}", world.id());
}

/// Checks that the id is its kind and then a uuid in its plain form.
///
/// # Panics
///
/// Where the scenario has no id, or what follows its kind is not a uuid in its plain form.
#[then("the rest of it is a uuid in its plain form")]
fn the_rest_is_a_plain_uuid(world: &mut Ids) {
    assert!(is_plain_uuid(world.id().uuid()), "{}", world.id());
}

/// Checks that the two ids differ.
///
/// # Panics
///
/// Where the two ids are the same, or the scenario has neither.
#[then("the two ids differ")]
fn the_two_ids_differ(world: &mut Ids) {
    assert_ne!(world.id.as_ref(), world.another.as_ref());
}

/// Checks that the two ids are the same.
///
/// # Panics
///
/// Where either id is missing, or they differ.
#[then("the two ids are the same")]
fn the_two_ids_are_the_same(world: &mut Ids) {
    assert!(
        world.id.is_some() && world.another.is_some(),
        "an id is missing"
    );
    assert_eq!(world.id.as_ref(), world.another.as_ref());
}

/// Checks the uuid of the id.
///
/// # Panics
///
/// Where the scenario has no id, or its uuid is not `uuid`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its uuid is {string}")]
fn its_uuid_is(world: &mut Ids, uuid: String) {
    assert_eq!(world.id().uuid(), uuid);
}

/// Checks the uuid taken from a writing.
///
/// # Panics
///
/// Where no uuid was taken, or it is not `uuid`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the uuid taken is {string}")]
fn the_uuid_taken_is(world: &mut Ids, uuid: String) {
    assert_eq!(world.taken.as_deref(), Some(uuid.as_str()));
}

/// Checks what the id was written down as.
///
/// # Panics
///
/// Where nothing was written down, or it is not `written`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what was written is {string}")]
fn what_was_written_is(world: &mut Ids, written: String) {
    assert_eq!(world.written.as_deref(), Some(written.as_str()));
}

/// Checks that reading an id was refused, and for breaking which rule.
///
/// # Panics
///
/// Where no reading was refused, or one was refused for breaking another rule than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Ids, code: String) {
    let refusal = world.refusal.expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

/// Checks that the last reading of an id was not refused.
///
/// # Panics
///
/// Where it was.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Ids) {
    assert_eq!(world.refusal, None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Ids::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/id.feature"
    )));
}
