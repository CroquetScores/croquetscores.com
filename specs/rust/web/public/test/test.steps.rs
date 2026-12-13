//! A test between two teams, in a real browser. The TypeScript steps are
//! `specs/web/public/test/test.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again. The views offered are said with a block's
//! (block.steps.rs).
use cucumber::then;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use regex::Regex;

use crate::support::modal_dialog::pattern_in_selector;
use crate::support::world::WebWorld;

const PLACES: [&str; 3] = ["first", "second", "third"];

/// Where `which` is counted from nought.
///
/// # Panics
///
/// Where `which` is not a place.
fn place_of(which: &str) -> i32 {
    let at = PLACES
        .iter()
        .position(|place| *place == which)
        .unwrap_or_else(|| panic!("There is no {which} place."));
    i32::try_from(at).expect("a small number")
}

fn table_of(world: &WebWorld) -> Locator {
    world.page().locator("main .test-matches")
}

fn match_at(world: &WebWorld, which: &str) -> Locator {
    table_of(world)
        .locator("tbody > tr.test-match")
        .nth(place_of(which))
}

fn game_at(world: &WebWorld, game: &str, which_match: &str) -> Locator {
    match_at(world, which_match)
        .locator(".test-game")
        .nth(place_of(game))
}

/// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be counted: {failure}"))
}

#[then(expr = "the test says each match is the best of {int}")]
async fn the_test_says_each_match_is_the_best_of(world: &mut WebWorld, games: u32) {
    assert_eq!(
        said(&world.page().locator("main .test-best-of")).await,
        format!("Each match is the best of {games}.")
    );
}

#[then(regex = r#"^the test's table is headed "(.*)" on the (left|right)$"#)]
async fn the_tests_table_is_headed_on_the(world: &mut WebWorld, team: String, side: String) {
    assert_eq!(
        said(
            &table_of(world)
                .locator("thead .test-team")
                .nth(i32::from(side != "left"))
        )
        .await,
        team
    );
}

#[then(regex = r#"^the (first|second|third) match of the test is "(.*)" against "(.*)"$"#)]
async fn the_nth_match_of_the_test_is_against(
    world: &mut WebWorld,
    which: String,
    left: String,
    right: String,
) {
    let sides = match_at(world, &which).locator(".test-side");
    assert_eq!(
        [said(&sides.nth(0)).await, said(&sides.nth(1)).await],
        [left, right]
    );
}

// As it is shown, each side's score with a hyphen between.
#[then(
    regex = r#"^the (first|second|third) game of the (first|second|third) match of the test is "(.*)"$"#
)]
async fn the_nth_game_of_the_nth_match_of_the_test_is(
    world: &mut WebWorld,
    game: String,
    which_match: String,
    words: String,
) {
    let scores = game_at(world, &game, &which_match).locator(".test-score");
    assert_eq!(
        format!(
            "{} - {}",
            said(&scores.nth(0)).await,
            said(&scores.nth(1)).await
        ),
        words
    );
}

#[then(
    regex = r"^the (first|second) side's score in the (first|second|third) game of the (first|second|third) match of the test is (not )?marked as won$"
)]
async fn the_sides_score_in_the_game_of_the_match_of_the_test_is_marked_as_won(
    world: &mut WebWorld,
    side: String,
    game: String,
    which_match: String,
    not: String,
) {
    let classes = game_at(world, &game, &which_match)
        .locator(".test-score")
        .nth(place_of(&side))
        .get_attribute("class")
        .await
        .unwrap_or_else(|failure| panic!("The score could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(
        Regex::new(r"\btest-won\b")
            .expect("the pattern")
            .is_match(&classes),
        not.is_empty(),
        "The score is drawn as {classes}."
    );
}

#[then(expr = "the test's {string} are {string} on the left and {string} on the right")]
async fn the_tests_are_on_the_left_and_on_the_right(
    world: &mut WebWorld,
    heading: String,
    left: String,
    right: String,
) {
    let row = table_of(world).locator("tfoot tr").filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(".test-total-name")
                .filter(FilterOptions::default().has_text(heading.as_str())),
        ),
    );
    let numbers = row.locator(".test-total-number");
    assert_eq!(
        [said(&numbers.nth(0)).await, said(&numbers.nth(1)).await],
        [left, right]
    );
}

fn total_names(world: &WebWorld) -> Locator {
    table_of(world).locator("tfoot .test-total-name")
}

#[then(expr = "the test has no {string} beneath its matches")]
async fn the_test_has_no_beneath_its_matches(world: &mut WebWorld, heading: String) {
    let named = total_names(world).locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{heading}$"))
    ));
    assert_eq!(count_of(&named).await, 0);
}

#[then(regex = r#"^the (first|second|third) total beneath the test's matches is headed "(.*)"$"#)]
async fn the_nth_total_beneath_the_tests_matches_is_headed(
    world: &mut WebWorld,
    which: String,
    heading: String,
) {
    assert_eq!(
        said(&total_names(world).nth(place_of(&which))).await,
        heading
    );
}

#[then(expr = "the view {string} is not offered")]
async fn the_view_is_not_offered(world: &mut WebWorld, name: String) {
    let offered = world.page().locator(format!(
        "main .competition-views .competition-view >> internal:has-text={}",
        pattern_in_selector(&format!("^{name}$"))
    ));
    assert_eq!(count_of(&offered).await, 0);
}
