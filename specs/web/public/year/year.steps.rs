//! What is a year's page's own. What its list shares with the home page's is said in
//! `specs/rust/web/support/tournament_lists.rs`. The TypeScript steps are
//! `specs/web/public/year/year.steps.ts`.
use cucumber::{given, then, when};

use crate::support::control::encoded;
use crate::support::tournament_lists::rows;
use crate::support::world::WebWorld;

async fn open_year(world: &WebWorld, year: i32) {
    world
        .page()
        .goto(&format!("{}/{year}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The page for {year} would not open: {failure}"));
}

#[given(expr = "the page for {int} is open")]
async fn the_page_for_is_open(world: &mut WebWorld, year: i32) {
    open_year(world, year).await;
}

#[when(expr = "the page for {int} is opened")]
async fn the_page_for_is_opened(world: &mut WebWorld, year: i32) {
    open_year(world, year).await;
}

#[when(regex = r#"^the page for (\d{4}) is opened for the (country|sport) "(.*)"$"#)]
async fn the_page_for_is_opened_for_the(
    world: &mut WebWorld,
    year: String,
    chosen: String,
    code: String,
) {
    world
        .page()
        .goto(
            &format!("{}/{year}?{chosen}={}", world.base_url, encoded(&code)),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page for {year} would not open: {failure}"));
}

#[then(regex = r"^(\d+) of the year's tournaments (?:is|are) listed$")]
async fn of_the_years_tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let listed = rows(world, "year's tournaments")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be counted: {failure}"));
    assert_eq!(listed, count);
}
