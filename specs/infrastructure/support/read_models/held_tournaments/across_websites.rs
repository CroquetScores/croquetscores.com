//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that ask across the websites.

use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::{
    TournamentOfWebsite, TournamentsByWebsite as _,
};
use cucumber::{then, when};

use super::HeldTournaments;

/// Looks for the tournaments of every website, with their sports.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where looking for them fails.
#[when(expr = "the tournaments of every website are looked for")]
async fn every_website_looked_for(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async { by_website.with_sports().await })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// The tournament `name` as the list last looked for found it.
///
/// # Panics
///
/// Where `name` is not among what was found.
pub(super) fn listed<'a>(world: &'a HeldTournaments, name: &str) -> &'a TournamentOfWebsite {
    world
        .listed
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} is not found: {:?}", world.listed))
}

/// Checks the tournament `name` was found for the sport `sport`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found for another sport.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found for the sport {string}")]
fn found_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(listed(world, &name).sport, sport);
}

/// Checks the list last looked for found nothing.
///
/// # Panics
///
/// Where it found a tournament.
#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut HeldTournaments) {
    assert!(world.listed.is_empty(), "{:?}", world.listed);
}

/// In the order it was found in, whichever was last looked for: a list of tournaments, or the rows
/// an account's list held.
///
/// # Panics
///
/// Where there is no tournament found in that place, or where it is another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) tournament found is "(.*)"$"#)]
fn the_place_found_is(world: &mut HeldTournaments, place: String, name: String) {
    let at = usize::from(place == "second");
    let found: Vec<&str> = if world.looked_for_a_list {
        world
            .listed
            .iter()
            .map(|found| found.name.as_str())
            .collect()
    } else {
        world.held.iter().map(|held| held.name.as_str()).collect()
    };
    assert_eq!(found.get(at), Some(&name.as_str()), "{found:?}");
}
