// The steps of test_group.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/test_group.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::test_group::{TestGroup, TestGroupCode};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Option<TestGroup>, ValidationError<TestGroupCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

impl Worlds {
    fn group(&self) -> Option<&TestGroup> {
        match self.made.as_ref().expect("no test group was made") {
            Ok(group) => group.as_ref(),
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    fn there_is_a_group(&self) -> &TestGroup {
        self.group().expect("there is no test group")
    }
}

#[when(expr = "the test group {string} is made")]
fn the_test_group_is_made(world: &mut Worlds, written: String) {
    world.made = Some(TestGroup::from(&unescape(&written)));
}

#[when(expr = "a test group of {int} characters is made")]
fn a_test_group_of_characters_is_made(world: &mut Worlds, length: usize) {
    world.made = Some(TestGroup::from(&"a".repeat(length)));
}

#[then(expr = "the test group is written {string}")]
fn the_test_group_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.there_is_a_group().as_str(), unescape(&written));
}

#[then("there is no test group")]
fn there_is_no_test_group(world: &mut Worlds) {
    assert!(world.group().is_none());
}

#[then(expr = "the test group's slug is {string}")]
fn the_test_groups_slug_is(world: &mut Worlds, slug: String) {
    let found = world.there_is_a_group().slug();
    assert_eq!(
        found.as_ref().map(|slug| slug.as_str()),
        Some(slug.as_str())
    );
}

#[then("the test group has no slug")]
fn the_test_group_has_no_slug(world: &mut Worlds) {
    assert!(world.there_is_a_group().slug().is_none());
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.group();
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no test group was made") {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value-objects/test_group.feature"
    )));
}
