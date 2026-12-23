//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that ask for a website's tournaments starting, underway or played since.

use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::{
    TournamentOfWebsite, TournamentsByWebsite as _, filter_for,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use super::HeldTournaments;
use super::across_websites::listed;
use super::held::millis_of;

#[given(expr = "a filter of the country {string}")]
fn a_filter_of_the_country(world: &mut HeldTournaments, country: String) {
    world.filter_chosen.country = Some(country);
}

#[given(expr = "a filter of the region {string}")]
fn a_filter_of_the_region(world: &mut HeldTournaments, region: String) {
    world.filter_chosen.region = Some(region);
}

#[given(expr = "a filter of the sport {string}")]
fn a_filter_of_the_sport(world: &mut HeldTournaments, sport: String) {
    world.filter_chosen.sport = Some(sport);
}

/// Those of `website` starting from `first` to `last`, narrowed by the filter the scenario chose,
/// made as the application makes it.
///
/// # Panics
///
/// Where `website` is not a website, the filter the scenario chose is refused, the database cannot
/// be reached, or the read model fails to look.
async fn starting_looked_for(world: &mut HeldTournaments, website: &str, first: &str, last: &str) {
    let website = Website::from_str(website).expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async {
            by_website
                .starting_between(website, first, last, &filter)
                .await
        })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Looks for the tournaments of croquetscores.com starting from `first` to `last`, narrowed by the
/// filter the scenario chose.
///
/// # Panics
///
/// Where the filter the scenario chose is refused, where the scenario's database cannot be made, or
/// where looking for them fails, as `starting_looked_for` says.
#[when(expr = "the tournaments starting from {string} to {string} are looked for")]
async fn starting_from_looked_for(world: &mut HeldTournaments, first: String, last: String) {
    starting_looked_for(world, "croquetscores.com", &first, &last).await;
}

/// Looks for the tournaments of `website` starting from `first` to `last`, narrowed by the filter
/// the scenario chose.
///
/// # Panics
///
/// Where `website` is not a website, where the filter the scenario chose is refused, where the
/// scenario's database cannot be made, or where looking for them fails, as `starting_looked_for`
/// says.
#[when(expr = "the tournaments starting on {string} from {string} to {string} are looked for")]
async fn starting_on_looked_for(
    world: &mut HeldTournaments,
    website: String,
    first: String,
    last: String,
) {
    starting_looked_for(world, &website, &first, &last).await;
}

/// Looks for the tournaments of croquetscores.com under way or starting from `first` to `last`,
/// started from `started_from`, narrowed by the filter the scenario chose.
///
/// # Panics
///
/// Where the filter the scenario chose is refused, where the scenario's database cannot be made, or
/// where looking for them fails.
#[when(
    expr = "the tournaments under way or starting from {string} to {string}, started from {string}, are looked for"
)]
async fn underway_or_starting_looked_for(
    world: &mut HeldTournaments,
    first: String,
    last: String,
    started_from: String,
) {
    let website = Website::from_str("croquetscores.com").expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async {
            by_website
                .underway_or_starting_between(website, &first, &last, &started_from, &filter)
                .await
        })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Those with a game changed at `since` or after, narrowed by the filter the scenario chose, made
/// as the application makes it: of the website the scenario last named, and of croquetscores.com
/// where it has named none.
///
/// # Panics
///
/// Where the website named is not a website, the filter the scenario chose is refused, `since` is
/// not a moment, the database cannot be reached, or the read model fails to look.
async fn played_since(world: &mut HeldTournaments, since: i64) -> Vec<TournamentOfWebsite> {
    let website = world.played_on.as_deref().unwrap_or("croquetscores.com");
    let website = Website::from_str(website).expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let since = ReadOnlyDate::from_millis(since).expect("a moment");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    standing
        .unit_of_work
        .in_transaction(|| async { by_website.played_since(website, since, &filter).await })
        .await
        .expect("looked for")
}

/// Looks for the tournaments with a game changed at `since` or after.
///
/// # Panics
///
/// Where `since` is not a moment, where the website last named is not a website, where the filter
/// the scenario chose is refused, where the scenario's database cannot be made, or where looking
/// for them fails, as `played_since` says.
#[when(expr = "the tournaments played since {string} are looked for")]
async fn played_since_looked_for(world: &mut HeldTournaments, since: String) {
    let listed = played_since(world, millis_of(&since)).await;
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Looks for the tournaments of `website` with a game changed at `since` or after.
///
/// # Panics
///
/// Where `since` is not a moment, where `website` is not a website, where the filter the scenario
/// chose is refused, where the scenario's database cannot be made, or where looking for them fails,
/// as `played_since` says.
#[when(expr = "the tournaments played on {string} since {string} are looked for")]
async fn played_on_since_looked_for(world: &mut HeldTournaments, website: String, since: String) {
    world.played_on = Some(website);
    let listed = played_since(world, millis_of(&since)).await;
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Found among those played since the moment, and not among those played since a millisecond after
/// it, which is what being last played then is: the list answers which were played since a moment,
/// and says nothing of when each was.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, where `moment` is not a moment, where
/// looking for those played since then fails as `played_since` says, or where the tournament was
/// not played since `moment` or was played after it.
#[then(expr = "{string} is held as last played at {string}")]
async fn held_as_last_played_at(world: &mut HeldTournaments, name: String, moment: String) {
    listed(world, &name);
    let at = millis_of(&moment);
    let since_then = played_since(world, at).await;
    assert!(
        since_then.iter().any(|found| found.name == name),
        "{name} was not played since {moment}: {since_then:?}"
    );
    let since_after = played_since(world, at + 1).await;
    assert!(
        since_after.iter().all(|found| found.name != name),
        "{name} was played after {moment}: {since_after:?}"
    );
}

/// Checks the tournament `name` was found as starting on `day`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as starting on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as starting on {string}")]
fn found_as_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).starts, day);
}

/// Checks the tournament `name` was found as finishing on `day`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as finishing on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as finishing on {string}")]
fn found_as_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).finishes, day);
}

/// Checks the tournament `name` was found as played in the country `country`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as played in another
/// country.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as played in the country {string}")]
fn found_as_played_in(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(listed(world, &name).country, country);
}

/// Checks the tournament `name` was found at `address`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found at the address {string}")]
fn found_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(listed(world, &name).address, address);
}
