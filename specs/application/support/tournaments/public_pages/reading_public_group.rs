//! The steps of reading a group of a tournament's tests, over the world of the application's
//! features about accounts and tournaments: askings sent through the mediator the application's
//! tournaments are stood up in, by the tournament's address and the group's slug, with nobody
//! signed in, and what they answered of the group and its tests. Its teams are read by the team
//! summary's steps, in `reading_public_team_summary.rs`, and what every page says of its tournament
//! in `reading_tournament_pages.rs`. Included by the steps of reading a group of a tournament's
//! tests.
use croquetscores_application::operations::tournaments::public_pages::public_group_of_tournament::{
    GroupToRead, PublicGroupOfTournament,
};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// The group's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a group's.
    fn group_answered(&self) -> &GroupToRead {
        self.page_answered_as::<GroupToRead>()
    }
}

/// Asks for the group `group` of the tournament at `address`, and counts what it asks of the
/// database.
///
/// # Panics
///
/// Where the page is refused, no part of the application has been stood up, or the asking panics on
/// its way through the mediator, as `Mediator::query` says.
#[given(
    expr = "the questions asked of the database for the group {string} of the tournament at {string} are counted"
)]
async fn questions_counted(world: &mut Accounts, group: String, address: String) {
    asked_for(world, group, address).await;
    world.questions_are_counted();
}

/// Asks for the group `group` of the tournament at `address`, keeping what it answered.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the group {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, group: String, address: String) {
    let outcome = world
        .page_asked_for(PublicGroupOfTournament {
            website: "croquetscores.com".to_owned(),
            address,
            group,
        })
        .await;
    world.page_answered(outcome, |page| page.summary.tournament.clone());
}

/// Checks what the group answered is called.
///
/// # Panics
///
/// Where it is called another name, or no group's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the group answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.group_answered().group.name, name);
}

/// Checks the slug the group answered is found at.
///
/// # Panics
///
/// Where it is found at another, or no group's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the group answered is found at {string}")]
fn found_at(world: &mut Accounts, slug: String) {
    assert_eq!(world.group_answered().group.slug, slug);
}

/// Checks where the group's test answered at the place `which` is found.
///
/// # Panics
///
/// Where it is found at another address, or no test is answered there; `which` is no place from
/// first to fifth; or no group's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the group's {word} test answered is found at {string}")]
fn test_found_at(world: &mut Accounts, which: String, address: String) {
    assert_eq!(
        world
            .group_answered()
            .tests
            .get(place(&which))
            .map(|test| test.address.as_str()),
        Some(address.as_str())
    );
}

/// Checks how many tests are answered in the group.
///
/// # Panics
///
/// Where another number are, or no group's page was answered.
#[then(expr = "{int} test(s) is/are answered in the group")]
fn so_many_tests(world: &mut Accounts, count: usize) {
    assert_eq!(world.group_answered().tests.len(), count);
}
