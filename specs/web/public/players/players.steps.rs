//! The players' page of a tournament. The TypeScript was
//! `specs/web/public/players/players.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::support::matching::exactly;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::page_reads::{attribute_of, count_of, trimmed_text_of};
use crate::support::pages::loaded;
use crate::support::world::WebWorld;

fn place_of(which: &str) -> i32 {
    ["first", "second", "third"]
        .iter()
        .position(|&each| each == which)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or_else(|| panic!("There is no {which} place."))
}

fn players(world: &WebWorld) -> Locator {
    world.page().locator("main .players > .player")
}

// The words exactly, rather than any player whose name holds them (`exactly`).
fn player_named(world: &WebWorld, name: &str) -> Locator {
    players(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!(".player-name >> {}", exactly(name))),
        ),
    )
}

#[when(expr = "the player {string} is pressed")]
async fn the_player_is_pressed(world: &mut WebWorld, name: String) {
    player_named(world, &name)
        .locator(".player-name")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    loaded(world).await;
}

#[then("the players' page says there are no players")]
async fn the_players_page_says_there_are_no_players(world: &mut WebWorld) {
    assert_eq!(
        count_of(
            &world.page().locator("main .players-none"),
            "The page could not be read"
        )
        .await,
        1
    );
}

#[then("the players' page does not say there are no players")]
async fn the_players_page_does_not_say_there_are_no_players(world: &mut WebWorld) {
    assert_eq!(
        count_of(
            &world.page().locator("main .players-none"),
            "The page could not be read"
        )
        .await,
        0
    );
}

#[then(regex = r#"^"(.*)" is (not )?among the players$"#)]
async fn is_among_the_players(world: &mut WebWorld, name: String, not: String) {
    assert_eq!(
        count_of(&player_named(world, &name), "The page could not be read").await,
        usize::from(not.is_empty())
    );
}

#[then(regex = r#"^the (first|second|third) player is "(.*)"$"#)]
async fn the_player_is(world: &mut WebWorld, which: String, name: String) {
    let found = players(world).nth(place_of(&which)).locator(".player-name");
    assert_eq!(
        trimmed_text_of(&found, "The page could not be read").await,
        name
    );
}

#[then(expr = "the player {string} represents {string}")]
async fn the_player_represents(world: &mut WebWorld, name: String, representing: String) {
    let found = player_named(world, &name).locator(".player-representing");
    assert_eq!(
        trimmed_text_of(&found, "The page could not be read").await,
        representing
    );
}

#[then(expr = "the player {string} represents nothing")]
async fn the_player_represents_nothing(world: &mut WebWorld, name: String) {
    assert_eq!(
        count_of(&player_named(world, &name), "The page could not be read").await,
        1
    );
    assert_eq!(
        count_of(
            &player_named(world, &name).locator(".player-representing"),
            "The page could not be read"
        )
        .await,
        0
    );
}

async fn colour_of(found: &Locator) -> String {
    found
        .evaluate::<String, ()>("(element) => getComputedStyle(element).color", None)
        .await
        .unwrap_or_else(|failure| panic!("Its colour could not be read: {failure}"))
}

// Drawn in another colour than the name, which on the panel is lighter: the name is a link, in
// the link's colour, and what they represent is in the muted ink, which is the lighter.
#[then(expr = "what the player {string} represents is lighter than their name")]
async fn what_the_player_represents_is_lighter_than_their_name(world: &mut WebWorld, name: String) {
    let found = player_named(world, &name);
    assert_ne!(
        colour_of(&found.locator(".player-representing")).await,
        colour_of(&found.locator(".player-name")).await
    );
}

fn flag_of(world: &WebWorld, name: &str) -> Locator {
    player_named(world, name).locator(".player-flag")
}

// The picture the flag is, as the site serves it, under whatever name it is given to be kept by.
#[then(expr = "the player {string} shows the flag of {string}")]
async fn the_player_shows_the_flag_of(world: &mut WebWorld, name: String, code: String) {
    let shown = attribute_of(&flag_of(world, &name), "src")
        .await
        .unwrap_or_default();
    assert!(
        shown.contains(&format!("/images/famfamfam/flags/{code}.")),
        "The flag shown is {shown}."
    );
}

#[then(expr = "the flag {string} flies is named {string}")]
async fn the_flag_flies_is_named(world: &mut WebWorld, name: String, country: String) {
    assert_eq!(
        attribute_of(&flag_of(world, &name), "alt").await,
        Some(country)
    );
}

// A tournament played by teams, team by team -------------------------------------------------

fn teams_on_page(world: &WebWorld) -> Locator {
    world.page().locator("main .players-team")
}

// The team's name read as a pattern, as the TypeScript reads it, and not escaped.
fn team_on_page(world: &WebWorld, name: &str) -> Locator {
    teams_on_page(world).filter(FilterOptions::default().has(world.page().locator(format!(
        ".players-team-name >> internal:has-text={}",
        pattern_in_selector(&format!("^{name}$"))
    ))))
}

async fn inner_text_of(found: &Locator) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
        .trim()
        .to_owned()
}

#[then(regex = r#"^the (first|second|third) team on the players' page is headed "(.*)"$"#)]
async fn the_team_on_the_players_page_is_headed(world: &mut WebWorld, which: String, name: String) {
    let found = teams_on_page(world)
        .nth(place_of(&which))
        .locator(".players-team-name");
    assert_eq!(inner_text_of(&found).await, name);
}

#[then(
    regex = r#"^the (first|second|third) player of the team "(.*)" on the players' page is "(.*)"$"#
)]
async fn the_player_of_the_team_on_the_players_page_is(
    world: &mut WebWorld,
    which: String,
    team: String,
    name: String,
) {
    let found = team_on_page(world, &team)
        .locator(".player")
        .nth(place_of(&which));
    assert_eq!(inner_text_of(&found).await, name);
}
