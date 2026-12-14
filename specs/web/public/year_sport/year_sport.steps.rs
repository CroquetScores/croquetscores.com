//! What is a sport's page in a year's own. What its list shares with the home page's and a
//! year's is said in `specs/rust/web/support/tournament_lists.rs`. The TypeScript steps are
//! `specs/web/public/year-sport/yearSport.steps.ts`.
use cucumber::{given, then, when};

use crate::support::control::encoded;
use crate::support::tournament_lists::rows;
use crate::support::world::WebWorld;

async fn open_sport_in_year(world: &WebWorld, sport: &str, year: i32, query: &str) {
    world
        .page()
        .goto(&format!("{}/{year}/{sport}{query}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The page for {sport} in {year} would not open: {failure}")
        });
}

#[given(expr = "the page for {string} in {int} is open")]
async fn the_page_for_in_is_open(world: &mut WebWorld, sport: String, year: i32) {
    open_sport_in_year(world, &sport, year, "").await;
}

#[when(expr = "the page for {string} in {int} is opened")]
async fn the_page_for_in_is_opened(world: &mut WebWorld, sport: String, year: i32) {
    open_sport_in_year(world, &sport, year, "").await;
}

#[when(expr = "the page for {string} in {int} is opened for the country {string}")]
async fn the_page_for_in_is_opened_for_the_country(
    world: &mut WebWorld,
    sport: String,
    year: i32,
    code: String,
) {
    open_sport_in_year(world, &sport, year, &format!("?country={}", encoded(&code))).await;
}

#[then(regex = r"^(\d+) of the sport's tournaments (?:is|are) listed$")]
async fn of_the_sports_tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let listed = rows(world, "sport's tournaments")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be counted: {failure}"));
    assert_eq!(listed, count);
}
