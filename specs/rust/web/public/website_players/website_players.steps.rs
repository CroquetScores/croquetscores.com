//! The page of players, drawn by the server with no scripting (`website_players.feature`). The
//! TypeScript steps are `specs/web/public/website-players/websitePlayers.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use url::Url;

use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::world::WebWorld;

fn search_box(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .players-search input[name='search']")
}

fn button(world: &WebWorld) -> Locator {
    world.page().locator("main .players-search button")
}

fn found(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .players-search-found .player-name")
}

/// `found` narrowed to what says `words` and nothing more, as the TypeScript steps narrow it with
/// a pattern of the words escaped.
fn saying_exactly(found: &Locator, words: &str) -> Locator {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    found.locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{escaped}$"))
    ))
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be counted: {failure}"))
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[then(expr = "the players' search box is called {string}")]
async fn the_players_search_box_is_called(world: &mut WebWorld, name: String) {
    let label = search_box(world)
        .get_attribute("aria-label")
        .await
        .unwrap_or_else(|failure| panic!("The search box could not be read: {failure}"));
    assert_eq!(label, Some(name));
}

#[then(expr = "the players' search button is called {string}")]
async fn the_players_search_button_is_called(world: &mut WebWorld, name: String) {
    let said = button(world)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The search button could not be read: {failure}"));
    assert_eq!(said.trim(), name);
}

#[then(expr = "the players' search box says {string}")]
async fn the_players_search_box_says(world: &mut WebWorld, text: String) {
    let said = search_box(world)
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The search box could not be read: {failure}"));
    assert_eq!(said, text);
}

#[given(expr = "{string} is typed as the players' search box")]
async fn is_typed_as_the_players_search_box(world: &mut WebWorld, text: String) {
    search_box(world)
        .fill(&text, None)
        .await
        .unwrap_or_else(|failure| panic!("{text} could not be typed: {failure}"));
}

// Waited for as the press is made, so that the page that loads is the one it leads to.
#[when("the players' search button is pressed")]
async fn the_players_search_button_is_pressed(world: &mut WebWorld) {
    let arrived = world
        .page()
        .expect_event("load", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be watched: {failure}"));
    button(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The search button could not be pressed: {failure}"));
    arrived
        .wait()
        .await
        .unwrap_or_else(|failure| panic!("No page loaded: {failure}"));
    loaded(world).await;
}

#[then(expr = "the address searches players for {string}")]
async fn the_address_searches_players_for(world: &mut WebWorld, text: String) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    let search = at
        .query_pairs()
        .find(|(name, _)| name == "search")
        .map(|(_, value)| value.into_owned());
    assert_eq!(search, Some(text));
}

#[then(regex = r"^the page found (\d+) players?$")]
async fn the_page_found_players(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(&found(world)).await, count);
}

#[then("the page lists no players")]
async fn the_page_lists_no_players(world: &mut WebWorld) {
    assert_eq!(count_of(&found(world)).await, 0);
}

#[then(regex = r"^the players' search (does not say|says) nobody was found$")]
async fn the_players_search_says_nobody_was_found(world: &mut WebWorld, which: String) {
    assert_eq!(
        count_of(&world.page().locator("main .players-search-none")).await,
        usize::from(which == "says")
    );
}

#[then("the players' search says what it is for")]
async fn the_players_search_says_what_it_is_for(world: &mut WebWorld) {
    assert_eq!(
        count_of(&world.page().locator("main .players-search-prompt")).await,
        1
    );
}

#[then(regex = r#"^"(.*)" is (not )?among the players the page found$"#)]
async fn is_among_the_players_the_page_found(world: &mut WebWorld, name: String, not: String) {
    assert_eq!(
        count_of(&saying_exactly(&found(world), &name)).await,
        usize::from(not.is_empty())
    );
}

#[then(regex = r#"^the (first|second) player the page found is "(.*)"$"#)]
async fn the_player_the_page_found_is(world: &mut WebWorld, which: String, name: String) {
    let place = i32::from(which != "first");
    let said = found(world)
        .nth(place)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The player could not be read: {failure}"));
    assert_eq!(said.trim(), name);
}

#[then(expr = "the navigation has {string}")]
async fn the_navigation_has(world: &mut WebWorld, name: String) {
    assert_eq!(
        count_of(&saying_exactly(
            &world.page().locator(".menu-links a"),
            &name
        ))
        .await,
        1
    );
}

#[when(expr = "{string} is pressed in the navigation")]
async fn is_pressed_in_the_navigation(world: &mut WebWorld, name: String) {
    saying_exactly(&world.page().locator(".menu-links a"), &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    loaded(world).await;
}

#[then("every word in the page's content but the players' names is in the test locale")]
async fn every_word_in_the_pages_content_but_the_players_names_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let stray = unmarked_within(world, "main", &[".player-name"]).await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}

#[then(regex = r"^the page (says|does not say) there are more players than it shows$")]
async fn the_page_says_there_are_more_players_than_it_shows(world: &mut WebWorld, which: String) {
    assert_eq!(
        count_of(&world.page().locator("main .search-more")).await,
        usize::from(which == "says")
    );
}

#[then("the blurb to refine the search is after the last player shown")]
async fn the_blurb_to_refine_the_search_is_after_the_last_player_shown(world: &mut WebWorld) {
    assert_eq!(
        count_of(
            &world
                .page()
                .locator("main .players-search-found + .search-more")
        )
        .await,
        1
    );
}
