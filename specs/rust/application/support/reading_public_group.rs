// The steps of reading a group of a tournament's tests, over the world of the application's
// features about accounts and tournaments: askings sent through the mediator the application's
// tournaments are stood up in, by the tournament's address and the group's slug, with nobody
// signed in, and what they answered of the group and its tests. Its teams are read by the team
// summary's steps, in reading_public_team_summary.rs, and what every page says of its tournament
// in reading_tournament_pages.rs. Included by the steps of reading a group of a tournament's tests.
use croquetscores_application::operations::tournaments::public_group_of_tournament::{
    GroupToRead, PublicGroupOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    fn group_answered(&self) -> &GroupToRead {
        self.page_answered_as::<GroupToRead>()
    }
}

#[when(expr = "the group {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, group: String, address: String) {
    let outcome = world
        .mediator()
        .query(PublicGroupOfTournament {
            website: "croquetscores.com".to_owned(),
            address,
            group,
        })
        .await;
    world.page_answered(outcome, |page| page.summary.tournament.clone());
}

#[then(expr = "the group answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.group_answered().group.name, name);
}

#[then(expr = "the group answered is found at {string}")]
fn found_at(world: &mut Accounts, slug: String) {
    assert_eq!(world.group_answered().group.slug, slug);
}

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

#[then(expr = "{int} test(s) is/are answered in the group")]
fn so_many_tests(world: &mut Accounts, count: usize) {
    assert_eq!(world.group_answered().tests.len(), count);
}
