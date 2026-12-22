//! The steps of the tournament's features about the tournament itself: what the tournament a
//! scenario creates is to be created as, and what an update says it is to be.

use croquetscores_domain::events::Maybe;
use cucumber::given;

use super::Tournaments;

#[given(expr = "the website {string}")]
fn the_website(world: &mut Tournaments, host: String) {
    world.creating.website = Some(host);
}

#[given(expr = "the tournament name {string}")]
fn the_tournament_name(world: &mut Tournaments, name: String) {
    world.creating.name = Some(name);
}

#[given(expr = "the tournament is to start at {int} milliseconds after the start of 1970")]
fn the_tournament_is_to_start_at(world: &mut Tournaments, count: i64) {
    world.creating.starts = Some(count);
}

#[given(expr = "the tournament is to finish at {int} milliseconds after the start of 1970")]
fn the_tournament_is_to_finish_at(world: &mut Tournaments, count: i64) {
    world.creating.finishes = Some(count);
}

#[given(expr = "the format {string}")]
fn the_format(world: &mut Tournaments, format: String) {
    world.creating.format = Some(format);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Tournaments, sport: String) {
    world.creating.sport = Some(sport);
}

#[given(expr = "the country {string}")]
fn the_country(world: &mut Tournaments, country: String) {
    world.creating.country = Some(country);
}

#[given(expr = "the region {string}")]
fn the_region(world: &mut Tournaments, region: String) {
    world.creating.region = Maybe::Value(region);
}

#[given("no region")]
fn no_region(world: &mut Tournaments) {
    world.creating.region = Maybe::Null;
}

#[given(expr = "the subtitle {string}")]
fn the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.creating.subtitle = Maybe::Value(subtitle);
}

#[given("no subtitle")]
fn no_subtitle(world: &mut Tournaments) {
    world.creating.subtitle = Maybe::Null;
}

/// Checks that the scenario has said nothing of level tests.
///
/// # Panics
///
/// Where it has said whether the tournament draws a level test.
#[given("nothing is said of level tests")]
fn nothing_is_said_of_level_tests(world: &mut Tournaments) {
    assert!(world.creating.level_tests_drawn.is_none());
}

#[given("the tournament is said to draw a level test")]
fn the_tournament_is_said_to_draw_a_level_test(world: &mut Tournaments) {
    world.creating.level_tests_drawn = Some(true);
}

#[given("the tournament is said not to draw a level test")]
fn the_tournament_is_said_not_to_draw_a_level_test(world: &mut Tournaments) {
    world.creating.level_tests_drawn = Some(false);
}

/// Checks that the scenario has said nothing of whether the tournament is national.
///
/// # Panics
///
/// Where it has said that it is.
#[given("nothing is said of whether the tournament is national")]
fn nothing_is_said_of_whether_national(world: &mut Tournaments) {
    assert!(world.creating.national.is_none());
}

/// Checks that the scenario has said nothing of whether the tournament is international.
///
/// # Panics
///
/// Where it has said that it is.
#[given("nothing is said of whether the tournament is international")]
fn nothing_is_said_of_whether_international(world: &mut Tournaments) {
    assert!(world.creating.international.is_none());
}

#[given("the tournament is said to be national")]
fn the_tournament_is_said_to_be_national(world: &mut Tournaments) {
    world.creating.national = Some(true);
}

#[given("the tournament is said to be international")]
fn the_tournament_is_said_to_be_international(world: &mut Tournaments) {
    world.creating.international = Some(true);
}

#[given(expr = "the update calls it {string}")]
fn the_update_calls_it(world: &mut Tournaments, name: String) {
    world.updating.name = Some(name);
}

#[given(expr = "the update starts it at {int} milliseconds after the start of 1970")]
fn the_update_starts_it_at(world: &mut Tournaments, count: i64) {
    world.updating.starts = Some(count);
}

#[given(expr = "the update finishes it at {int} milliseconds after the start of 1970")]
fn the_update_finishes_it_at(world: &mut Tournaments, count: i64) {
    world.updating.finishes = Some(count);
}

#[given(expr = "the update plays it in the format {string}")]
fn the_update_plays_it_in_the_format(world: &mut Tournaments, format: String) {
    world.updating.format = Some(format);
}

#[given(expr = "the update plays it in the sport {string}")]
fn the_update_plays_it_in_the_sport(world: &mut Tournaments, sport: String) {
    world.updating.sport = Some(sport);
}

#[given(expr = "the update puts it in the region {string}")]
fn the_update_puts_it_in_the_region(world: &mut Tournaments, region: String) {
    world.updating.region = Maybe::Value(region);
}

#[given("the update puts it in no region")]
fn the_update_puts_it_in_no_region(world: &mut Tournaments) {
    world.updating.region = Maybe::Null;
}

#[given(expr = "the update gives it the subtitle {string}")]
fn the_update_gives_it_the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.updating.subtitle = Maybe::Value(subtitle);
}

#[given("the update draws a level test")]
fn the_update_draws_a_level_test(world: &mut Tournaments) {
    world.updating.level_tests_drawn = Some(true);
}

#[given("the update makes it an international event")]
fn the_update_makes_it_an_international_event(world: &mut Tournaments) {
    world.updating.international = Some(true);
}
