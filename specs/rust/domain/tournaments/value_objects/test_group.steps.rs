//! The steps of `test_group.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/test_group.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::value_objects::test_group::{TestGroup, TestGroupCode};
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

type Made = Result<Option<TestGroup>, ValidationError<TestGroupCode>>;

/// The test group the scenario made, if any, or why it was refused.
#[derive(Debug, Default, World)]
struct TestGroups {
    made: Option<Made>,
}

impl TestGroups {
    /// What became of the test group the scenario made.
    ///
    /// # Panics
    ///
    /// Where no test group was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no test group was made")
    }

    /// The test group the scenario made, or nothing where what it made was no test group.
    ///
    /// # Panics
    ///
    /// Where no test group was made, or it was refused.
    fn group(&self) -> Option<&TestGroup> {
        expect_made(self.made()).as_ref()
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
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the test group {string} is made")]
fn the_test_group_is_made(world: &mut TestGroups, written: String) {
    world.made = Some(TestGroup::new(&unescape(&written)));
}

#[when(expr = "a test group of {int} characters is made")]
fn a_test_group_of_characters_is_made(world: &mut TestGroups, length: usize) {
    world.made = Some(TestGroup::new(&"a".repeat(length)));
}

/// Checks how the test group made is written.
///
/// # Panics
///
/// Where the test group is not written `written`, or there is no test group, as `there_is_a_group`
/// says; or where `written` has something escaped in it that a scenario cannot write, as `unescape`
/// says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test group is written {string}")]
fn the_test_group_is_written(world: &mut TestGroups, written: String) {
    assert_eq!(world.there_is_a_group().as_str(), unescape(&written));
}

/// Checks that what was made was no test group.
///
/// # Panics
///
/// Where a test group was made, or nothing was made, or it was refused.
#[then("there is no test group")]
fn there_is_no_test_group(world: &mut TestGroups) {
    assert!(world.group().is_none());
}

/// Checks the slug of the test group made.
///
/// # Panics
///
/// Where the test group's slug is not `slug`, or it has none, or there is no test group, as
/// `there_is_a_group` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test group's slug is {string}")]
fn the_test_groups_slug_is(world: &mut TestGroups, slug: String) {
    let found = world.there_is_a_group().slug();
    assert_eq!(found.as_ref().map(Slug::as_str), Some(slug.as_str()));
}

/// Checks that the test group made has no slug.
///
/// # Panics
///
/// Where the test group has a slug, or there is no test group, as `there_is_a_group` says.
#[then("the test group has no slug")]
fn the_test_group_has_no_slug(world: &mut TestGroups) {
    assert!(world.there_is_a_group().slug().is_none());
}

/// Checks that the test group was not refused.
///
/// # Panics
///
/// Where nothing was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut TestGroups) {
    expect_made(world.made());
}

/// Checks that the test group was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, it was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut TestGroups, code: String) {
    assert_refused_for_unshown(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        TestGroups::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/test_group.feature"
            )),
    );
}
