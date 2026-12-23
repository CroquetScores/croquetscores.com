//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that say what a tournament is to be before it is made.

use cucumber::given;

use super::{HeldTournaments, ToBe};

/// A tournament of one day on Croquet Scores unless the scenario says otherwise, played in the
/// region "vic" of the country "au".
///
/// # Panics
///
/// Where the scenario has already said what a tournament called `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a tournament {string} to start on {string}")]
fn a_tournament_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    // A second would be one nothing asks, since what a tournament is to be is found by its name,
    // and a scenario saying it twice would pass on whichever came first.
    assert!(
        world.to_be.iter().all(|(called, _)| *called != name),
        "{name} is already to be."
    );
    let starts = format!("{day}T00:00:00.000Z");
    world.to_be.push((
        name.clone(),
        ToBe {
            name,
            finishes: starts.clone(),
            starts,
            format: "Standard".to_owned(),
            sport: "ac".to_owned(),
            country: "au".to_owned(),
            region: Some("vic".to_owned()),
            website: "croquetscores.com".to_owned(),
            national: false,
            international: false,
            subtitle: None,
            level_tests_drawn: false,
        },
    ));
}

/// Says the tournament `name` is to finish on `day`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to finish on {string}")]
fn to_finish_on(world: &mut HeldTournaments, name: String, day: String) {
    world.the_to_be_of(&name).finishes = format!("{day}T00:00:00.000Z");
}

/// In the first sport the website offers, since a tournament on Gateball Scores is a game of
/// gateball whatever else it is.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be on the website {string}")]
fn to_be_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    let to_be = world.the_to_be_of(&name);
    let sport = if website == "gateballscores.com" {
        "gb"
    } else {
        "ac"
    };
    sport.clone_into(&mut to_be.sport);
    to_be.website = website;
}

/// Says the tournament `name` is to be for the sport `sport`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be for the sport {string}")]
fn to_be_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    world.the_to_be_of(&name).sport = sport;
}

/// Says the tournament `name` is to be played in the country `country`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    world.the_to_be_of(&name).country = country;
}

/// Says the tournament `name` is to be played in the region `region`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    world.the_to_be_of(&name).region = Some(region);
}

/// Says the tournament `name` is to be played in no region.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in no region")]
fn to_be_played_in_no_region(world: &mut HeldTournaments, name: String) {
    world.the_to_be_of(&name).region = None;
}

/// Says the tournament `name` is to be national, and not international.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be national")]
fn to_be_national(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (true, false);
}

/// Says the tournament `name` is to be international, and not national.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be international")]
fn to_be_international(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (false, true);
}
