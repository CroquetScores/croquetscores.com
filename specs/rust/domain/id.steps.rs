// The steps of id.feature, carried out against rust/crates/domain/src/id.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and
// there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::id::{Id, IdError, IdKind, uuid_of};
use cucumber::{World, given, then, when};

// The only kind there is here, which exists to exercise what every kind of id
// has in common.
#[derive(Debug)]
struct Example;

impl IdKind for Example {
    const KIND: &'static str = "example";
}

type ExampleId = Id<Example>;

#[derive(Debug, Default, World)]
struct Ids {
    id: Option<ExampleId>,
    another: Option<ExampleId>,
    refusal: Option<IdError>,
    written: Option<String>,
    taken: Option<String>,
}

impl Ids {
    fn id(&self) -> &ExampleId {
        self.id.as_ref().expect("there is no id")
    }

    fn read(&mut self, written: &str) -> Option<ExampleId> {
        match ExampleId::from_str(written) {
            Ok(id) => Some(id),
            Err(refusal) => {
                self.refusal = Some(refusal);
                None
            }
        }
    }
}

// There is one kind, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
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

#[when(expr = "an id is read from {string}")]
fn an_id_is_read_from(world: &mut Ids, written: String) {
    world.id = world.read(&written);
}

#[when(expr = "another id is read from {string}")]
fn another_id_is_read_from(world: &mut Ids, written: String) {
    world.another = world.read(&written);
}

#[when("an id is read from what was written")]
fn an_id_is_read_from_what_was_written(world: &mut Ids) {
    let written = world.written.clone().expect("nothing was written");
    world.another = world.read(&written);
}

#[when("it is written down")]
fn it_is_written_down(world: &mut Ids) {
    world.written = Some(world.id().to_string());
}

#[when(expr = "the uuid is taken from the writing {string}")]
fn the_uuid_is_taken_from_the_writing(world: &mut Ids, written: String) {
    world.taken = Some(uuid_of(&written).to_owned());
}

#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Ids, start: String) {
    assert!(world.id().value().starts_with(&start), "{}", world.id());
}

#[then("the rest of it is a uuid in its plain form")]
fn the_rest_is_a_plain_uuid(world: &mut Ids) {
    assert!(
        croquetscores_domain::id::is_plain_uuid(world.id().uuid()),
        "{}",
        world.id()
    );
}

#[then("the two ids differ")]
fn the_two_ids_differ(world: &mut Ids) {
    assert_ne!(world.id.as_ref(), world.another.as_ref());
}

#[then("the two ids are the same")]
fn the_two_ids_are_the_same(world: &mut Ids) {
    assert!(
        world.id.is_some() && world.another.is_some(),
        "an id is missing"
    );
    assert_eq!(world.id.as_ref(), world.another.as_ref());
}

#[then(expr = "its uuid is {string}")]
fn its_uuid_is(world: &mut Ids, uuid: String) {
    assert_eq!(world.id().uuid(), uuid);
}

#[then(expr = "the uuid taken is {string}")]
fn the_uuid_taken_is(world: &mut Ids, uuid: String) {
    assert_eq!(world.taken.as_deref(), Some(uuid.as_str()));
}

#[then(expr = "what was written is {string}")]
fn what_was_written_is(world: &mut Ids, written: String) {
    assert_eq!(world.written.as_deref(), Some(written.as_str()));
}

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
        "/../../../specs/rust/domain/id.feature"
    )));
}
