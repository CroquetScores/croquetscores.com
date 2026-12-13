//! A player's page: their games and their competitions. The TypeScript is
//! `specs/web/public/player/player.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{BoundingBox, FilterOptions};

use crate::support::struck_through::is_struck_through;
use crate::support::world::WebWorld;

const PLACES: [&str; 3] = ["first", "second", "third"];

fn place_of(which: &str) -> i32 {
    PLACES
        .iter()
        .position(|&each| each == which)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or_else(|| panic!("There is no {which} place."))
}

fn games(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .player-games-list > .player-game")
}

fn competitions(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .player-competitions-list .player-competition")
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

// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[when(regex = r"^the opponent in the (first|second|third) of the player's games is pressed$")]
async fn the_opponent_in_the_players_games_is_pressed(world: &mut WebWorld, which: String) {
    games(world)
        .nth(place_of(&which))
        .locator(".player-game-opponent")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The opponent could not be pressed: {failure}"));
    loaded(world).await;
}

#[when(expr = "the competition {string} of the player is pressed")]
async fn the_competition_of_the_player_is_pressed(world: &mut WebWorld, name: String) {
    competitions(world)
        .filter(FilterOptions::default().has_text(name.as_str()))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    loaded(world).await;
}

// Its games ----------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) of the player's games says "(.*)"$"#)]
async fn the_players_game_says(world: &mut WebWorld, which: String, words: String) {
    assert_eq!(said(&games(world).nth(place_of(&which))).await, words);
}

fn no_games(world: &WebWorld) -> Locator {
    world.page().locator("main .player-games-none")
}

#[then(regex = r"^the (first|second|third) of the player's games is (not )?marked as withdrawn$")]
async fn the_players_game_is_marked_as_withdrawn(world: &mut WebWorld, which: String, not: String) {
    let marked = games(world)
        .nth(place_of(&which))
        .get_attribute("data-withdrawn")
        .await
        .unwrap_or_else(|failure| panic!("The game could not be read: {failure}"))
        .is_some();
    assert_eq!(marked, not.is_empty());
}

#[then(regex = r"^the (first|second|third) of the player's games is struck through$")]
async fn the_players_game_is_struck_through(world: &mut WebWorld, which: String) {
    assert!(
        is_struck_through(&games(world).nth(place_of(&which))).await,
        "The {which} game is not struck through."
    );
}

#[then("the page says the player has no games")]
async fn the_page_says_the_player_has_no_games(world: &mut WebWorld) {
    assert_eq!(count_of(&no_games(world)).await, 1);
}

#[then("the page does not say the player has no games")]
async fn the_page_does_not_say_the_player_has_no_games(world: &mut WebWorld) {
    assert_eq!(count_of(&no_games(world)).await, 0);
}

// Its competitions ---------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) of the player's competitions is "(.*)"$"#)]
async fn the_players_competition_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(said(&competitions(world).nth(place_of(&which))).await, name);
}

#[then(expr = "{string} is not among the player's competitions")]
async fn is_not_among_the_players_competitions(world: &mut WebWorld, name: String) {
    let theirs = competitions(world)
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The competitions could not be read: {failure}"));
    assert!(
        !theirs.iter().any(|each| each.trim() == name),
        "{name} is among them."
    );
}

#[then("the page says the player is in no competition")]
async fn the_page_says_the_player_is_in_no_competition(world: &mut WebWorld) {
    assert_eq!(
        count_of(&world.page().locator("main .player-competitions-none")).await,
        1
    );
}

// How it is laid out -------------------------------------------------------------------------

async fn box_of(found: &Locator) -> BoundingBox {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
        .expect("It is not on the page.")
}

#[then("the player's competitions are to the right of their games")]
async fn the_players_competitions_are_to_the_right_of_their_games(world: &mut WebWorld) {
    let their_games = box_of(&world.page().locator("main .player-games")).await;
    let theirs = box_of(&world.page().locator("main .player-competitions")).await;
    assert!(
        theirs.x >= their_games.x + their_games.width,
        "They start {} pixels across.",
        theirs.x
    );
}

#[then("the player's competitions are above their games")]
async fn the_players_competitions_are_above_their_games(world: &mut WebWorld) {
    let their_games = box_of(&world.page().locator("main .player-games")).await;
    let theirs = box_of(&world.page().locator("main .player-competitions")).await;
    assert!(
        theirs.y + theirs.height <= their_games.y,
        "They end {} pixels down.",
        theirs.y + theirs.height
    );
}
