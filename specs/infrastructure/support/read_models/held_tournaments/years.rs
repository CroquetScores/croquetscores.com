//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that ask for a website's years.

use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite as _;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{then, when};

use super::HeldTournaments;

/// The years of a website, of one sport where the scenario says, asked as the application asks.
///
/// # Panics
///
/// Where `website` is not a website, `sport` is not a sport, the database cannot be reached, or the
/// read model fails to look.
async fn years_looked_for(world: &mut HeldTournaments, website: &str, sport: Option<&str>) {
    let website = Website::from_str(website).expect("a website");
    let sport = sport.map(|code| Sport::from_str(code).expect("a sport"));
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let years = standing
        .unit_of_work
        .in_transaction(|| async { by_website.years_of(website, sport).await })
        .await
        .expect("looked for");
    world.years = years;
}

/// Looks for the years of the website `website`.
///
/// # Panics
///
/// Where `website` is not a website, where the scenario's database cannot be made, or where looking
/// for them fails, as `years_looked_for` says.
#[when(expr = "the years of {string} are looked for")]
async fn years_of_looked_for(world: &mut HeldTournaments, website: String) {
    years_looked_for(world, &website, None).await;
}

/// Looks for the years of the website `website` for the sport `sport`.
///
/// # Panics
///
/// Where `website` is not a website, where `sport` is not a sport, where the scenario's database
/// cannot be made, or where looking for them fails, as `years_looked_for` says.
#[when(expr = "the years of {string} for the sport {string} are looked for")]
async fn years_of_the_sport_looked_for(
    world: &mut HeldTournaments,
    website: String,
    sport: String,
) {
    years_looked_for(world, &website, Some(&sport)).await;
}

/// Checks the year found in the first or second place is `year`.
///
/// # Panics
///
/// Where there is no year found in that place, or where it is another year.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the (first|second) year is (\d+)$")]
fn the_place_year_is(world: &mut HeldTournaments, place: String, year: i32) {
    let at = usize::from(place == "second");
    assert_eq!(world.years.get(at), Some(&year), "{:?}", world.years);
}

/// Checks `count` years were found.
///
/// # Panics
///
/// Where another number was found.
#[then(regex = r"^(\d+) years? (?:is|are) found$")]
fn so_many_years_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.years.len(), count, "{:?}", world.years);
}

/// Checks no year was found.
///
/// # Panics
///
/// Where a year was found.
#[then(expr = "no year is found")]
fn no_year_is_found(world: &mut HeldTournaments) {
    assert!(world.years.is_empty(), "{:?}", world.years);
}
