//! The order of play of a tournament. The TypeScript is
//! `specs/web/public/order-of-play/orderOfPlay.steps.ts`.
//!
//! A game is said in the words the tournament's page says it in (`tournament.steps.rs`), since it
//! is shown as that page shows it. What is here is what a game of a block's does not show.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::support::world::WebWorld;

fn place_of(which: &str, places: &[&str]) -> i32 {
    places
        .iter()
        .position(|&each| each == which)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or_else(|| panic!("There is no {which} place."))
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[then(regex = r"^the (first|second|third) game names no competition$")]
async fn the_game_names_no_competition(world: &mut WebWorld, which: String) {
    let at = place_of(&which, &["first", "second", "third"]);
    let named = world
        .page()
        .locator("main :is(.games, .games-table) .game")
        .nth(at)
        .locator(".game-competition");
    assert_eq!(count_of(&named).await, 0);
}

// The headings above the games, and the way back beneath them. A heading is found by its words,
// and marked as sorted by what it says of itself.

fn headings(world: &WebWorld) -> Locator {
    world.page().locator("main .games-table thead th")
}

// Any heading holding the words, as Playwright's `hasText` with text finds it: case and spaces
// aside, and anywhere within.
fn heading_named(world: &WebWorld, words: &str) -> Locator {
    headings(world).filter(playwright_rs::protocol::FilterOptions::default().has_text(words))
}

fn way_back(world: &WebWorld) -> Locator {
    world.page().locator("main p.games-usual a")
}

#[then(regex = r#"^the (first|second) heading of the games is "(.*)"$"#)]
async fn the_heading_of_the_games_is(world: &mut WebWorld, which: String, words: String) {
    let at = i32::from(which != "first");
    // The arrow that marks a sorting is drawn in the heading, so only the words are compared.
    let said = headings(world)
        .nth(at)
        .locator(".games-column-words")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(said.trim(), words);
}

#[then("the games have no headings")]
async fn the_games_have_no_headings(world: &mut WebWorld) {
    assert_eq!(count_of(&headings(world)).await, 0);
}

#[given(expr = "the heading {string} of the games is pressed")]
#[when(expr = "the heading {string} of the games is pressed")]
async fn the_heading_of_the_games_is_pressed(world: &mut WebWorld, words: String) {
    heading_named(world, &words)
        .locator("a")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The heading {words} could not be pressed: {failure}"));
    loaded(world).await;
}

#[then(regex = r#"^the heading "(.*)" of the games is marked as sorted (ascending|descending)$"#)]
async fn the_heading_of_the_games_is_marked_as_sorted(
    world: &mut WebWorld,
    words: String,
    way: String,
) {
    let sorted = heading_named(world, &words)
        .get_attribute("aria-sort")
        .await
        .unwrap_or_else(|failure| panic!("The heading {words} could not be read: {failure}"));
    assert_eq!(sorted, Some(way));
}

#[then(expr = "the heading {string} of the games is not marked as sorted")]
async fn the_heading_of_the_games_is_not_marked_as_sorted(world: &mut WebWorld, words: String) {
    let sorted = heading_named(world, &words)
        .get_attribute("aria-sort")
        .await
        .unwrap_or_else(|failure| panic!("The heading {words} could not be read: {failure}"));
    assert_eq!(sorted, None);
}

#[then("the games offer the way back to their usual order")]
async fn the_games_offer_the_way_back_to_their_usual_order(world: &mut WebWorld) {
    assert_eq!(count_of(&way_back(world)).await, 1);
}

#[then("the games offer no way back to their usual order")]
async fn the_games_offer_no_way_back_to_their_usual_order(world: &mut WebWorld) {
    assert_eq!(count_of(&way_back(world)).await, 0);
}

#[given("the way back to the usual order of the games is pressed")]
#[when("the way back to the usual order of the games is pressed")]
async fn the_way_back_to_the_usual_order_of_the_games_is_pressed(world: &mut WebWorld) {
    way_back(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way back could not be pressed: {failure}"));
    loaded(world).await;
}
