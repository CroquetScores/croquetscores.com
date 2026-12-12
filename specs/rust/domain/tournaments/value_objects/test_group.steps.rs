//! The steps of `test_group.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/test_group.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::test_group::{TestGroup, TestGroupCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Option<TestGroup>, ValidationError<TestGroupCode>>;

/// The test group the scenario made, if any, or why it was refused.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

impl Worlds {
    /// The test group the scenario made, or nothing where what it made was no test group.
    ///
    /// # Panics
    ///
    /// Where no test group was made, or it was refused.
    fn group(&self) -> Option<&TestGroup> {
        match self.made.as_ref().expect("no test group was made") {
            Ok(group) => group.as_ref(),
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    /// The test group the scenario made, which there has to be.
    ///
    /// # Panics
    ///
    /// Where no test group was made, it was refused, or what was made was no test group.
    fn there_is_a_group(&self) -> &TestGroup {
        self.group().expect("there is no test group")
    }
}

/// Makes the test group `written`.
///
/// # Panics
///
/// Where `written` has something escaped in it that a scenario cannot write, as `unescape` says.
#[when(expr = "the test group {string} is made")]
fn the_test_group_is_made(world: &mut Worlds, written: String) {
    world.made = Some(TestGroup::new(&unescape(&written)));
}

#[when(expr = "a test group of {int} characters is made")]
fn a_test_group_of_characters_is_made(world: &mut Worlds, length: usize) {
    world.made = Some(TestGroup::new(&"a".repeat(length)));
}

/// Checks how the test group made is written.
///
/// # Panics
///
/// Where the test group is not written `written`, or there is no test group, as `there_is_a_group`
/// says; or where `written` has something escaped in it that a scenario cannot write, as `unescape`
/// says.
#[then(expr = "the test group is written {string}")]
fn the_test_group_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.there_is_a_group().as_str(), unescape(&written));
}

/// Checks that what was made was no test group.
///
/// # Panics
///
/// Where a test group was made, or nothing was made, or it was refused.
#[then("there is no test group")]
fn there_is_no_test_group(world: &mut Worlds) {
    assert!(world.group().is_none());
}

/// Checks the slug of the test group made.
///
/// # Panics
///
/// Where the test group's slug is not `slug`, or it has none, or there is no test group, as
/// `there_is_a_group` says.
#[then(expr = "the test group's slug is {string}")]
fn the_test_groups_slug_is(world: &mut Worlds, slug: String) {
    let found = world.there_is_a_group().slug();
    assert_eq!(
        found.as_ref().map(|slug| slug.as_str()),
        Some(slug.as_str())
    );
}

/// Checks that the test group made has no slug.
///
/// # Panics
///
/// Where the test group has a slug, or there is no test group, as `there_is_a_group` says.
#[then("the test group has no slug")]
fn the_test_group_has_no_slug(world: &mut Worlds) {
    assert!(world.there_is_a_group().slug().is_none());
}

/// Checks that the test group was not refused.
///
/// # Panics
///
/// Where nothing was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.group();
}

/// Checks that the test group was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, it was not refused, or it was refused for breaking another rule.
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
        "/../../../specs/rust/domain/tournaments/value_objects/test_group.feature"
    )));
}
