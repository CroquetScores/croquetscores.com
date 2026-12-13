//! A tournament's page and the lists of games it and other pages draw, in a real browser. The
//! TypeScript steps are `specs/web/public/tournament/tournament.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::BoundingBox;

use crate::support::marks::unmarked_within;
use crate::support::placed::{assert_below, assert_beside, assert_on_one_line};
use crate::support::struck_through::{is_meta_data_struck_through, is_struck_through};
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

fn game_at(world: &WebWorld, which: &str) -> Locator {
    world
        .page()
        .locator("main :is(.games, .games-table) .game")
        .nth(place_of(which))
}

/// The winner's line is the first of a game, and the loser's the second.
fn line_of(world: &WebWorld, line: &str, which: &str) -> Locator {
    game_at(world, which).locator(if line == "first" {
        ".game-winner"
    } else {
        ".game-loser"
    })
}

async fn text_of(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be counted: {failure}"))
}

async fn attribute_of(found: &Locator, name: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("Its {name} could not be read: {failure}"))
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[given(expr = "the page at {string} is open")]
async fn the_page_at_is_open(world: &mut WebWorld, path: String) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

#[when(regex = r"^the competition of the (first|second|third) game is pressed$")]
async fn the_competition_of_the_nth_game_is_pressed(world: &mut WebWorld, which: String) {
    game_at(world, &which)
        .locator(".game-competition a")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The competition could not be pressed: {failure}"));
    loaded(world).await;
}

// What the page says -------------------------------------------------------------------------

#[then("the page says there are no games")]
async fn the_page_says_there_are_no_games(world: &mut WebWorld) {
    assert_eq!(count_of(&world.page().locator("main .games-none")).await, 1);
}

#[then("the page's content has no main heading")]
async fn the_pages_content_has_no_main_heading(world: &mut WebWorld) {
    world
        .page()
        .locator("main")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page has no content: {failure}"));
    assert_eq!(count_of(&world.page().locator("main h1")).await, 0);
}

#[then("the page does not say there are no games")]
async fn the_page_does_not_say_there_are_no_games(world: &mut WebWorld) {
    assert_eq!(count_of(&world.page().locator("main .games-none")).await, 0);
}

#[then(regex = r#"^the (first|second|third) game is of "(.*)" beating "(.*)"$"#)]
async fn the_nth_game_is_of_beating(
    world: &mut WebWorld,
    which: String,
    winner: String,
    loser: String,
) {
    assert_eq!(
        [
            text_of(&line_of(world, "first", &which).locator(".game-name")).await,
            text_of(&line_of(world, "second", &which).locator(".game-name")).await,
        ],
        [winner, loser]
    );
}

#[then(regex = r"^the (first|second|third) game is (not )?marked as withdrawn$")]
async fn the_nth_game_is_marked_as_withdrawn(world: &mut WebWorld, which: String, not: String) {
    assert_eq!(
        attribute_of(&game_at(world, &which), "data-withdrawn")
            .await
            .is_some(),
        not.is_empty()
    );
}

#[then(regex = r"^the (first|second|third) game is struck through$")]
async fn the_nth_game_is_struck_through(world: &mut WebWorld, which: String) {
    for line in ["first", "second"] {
        for part in ["name", "score"] {
            assert!(
                is_struck_through(
                    &line_of(world, line, &which)
                        .locator(format!(".game-{part}"))
                        .first()
                )
                .await,
                "The {part} of the {line} line is not struck through."
            );
        }
    }
}

// A game's lines -----------------------------------------------------------------------------

#[then(regex = r#"^the (first|second) line of the (first|second|third) game names "(.*)"$"#)]
async fn the_line_of_the_game_names(
    world: &mut WebWorld,
    line: String,
    which: String,
    name: String,
) {
    assert_eq!(
        text_of(&line_of(world, &line, &which).locator(".game-name")).await,
        name
    );
}

#[then(regex = r#"^the (first|second) line of the (first|second|third) game scores "(.*)"$"#)]
async fn the_line_of_the_game_scores(
    world: &mut WebWorld,
    line: String,
    which: String,
    score: String,
) {
    assert_eq!(
        text_of(&line_of(world, &line, &which).locator(".game-score")).await,
        score
    );
}

#[then(regex = r#"^the (first|second) line of the (first|second|third) game ends with "(.*)"$"#)]
async fn the_line_of_the_game_ends_with(
    world: &mut WebWorld,
    line: String,
    which: String,
    words: String,
) {
    let said = text_of(&line_of(world, &line, &which)).await;
    assert!(said.ends_with(&words), "It says {said}.");
}

#[then(regex = r#"^the (first|second) line of the (first|second|third) game represents "(.*)"$"#)]
async fn the_line_of_the_game_represents(
    world: &mut WebWorld,
    line: String,
    which: String,
    representing: String,
) {
    assert_eq!(
        text_of(&line_of(world, &line, &which).locator(".game-representing")).await,
        representing
    );
}

#[then(regex = r"^the (first|second) line of the (first|second|third) game represents nothing$")]
async fn the_line_of_the_game_represents_nothing(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_eq!(
        count_of(&line_of(world, &line, &which).locator(".game-representing")).await,
        0
    );
}

fn flag_on(world: &WebWorld, line: &str, which: &str) -> Locator {
    line_of(world, line, which).locator(".game-flag")
}

// The picture the flag is, as the site serves it, under whatever name it is given to be kept by.
#[then(
    regex = r#"^the (first|second) line of the (first|second|third) game shows the flag of "(.*)"$"#
)]
async fn the_line_of_the_game_shows_the_flag_of(
    world: &mut WebWorld,
    line: String,
    which: String,
    code: String,
) {
    let shown = attribute_of(&flag_on(world, &line, &which), "src")
        .await
        .unwrap_or_default();
    assert!(
        shown.contains(&format!("/images/famfamfam/flags/{code}.")),
        "The flag shown is {shown}."
    );
}

#[then(regex = r"^the (first|second) line of the (first|second|third) game shows no flag$")]
async fn the_line_of_the_game_shows_no_flag(world: &mut WebWorld, line: String, which: String) {
    assert_eq!(count_of(&flag_on(world, &line, &which)).await, 0);
}

#[then(
    regex = r#"^the flag on the (first|second) line of the (first|second|third) game is named "(.*)"$"#
)]
async fn the_flag_on_the_line_of_the_game_is_named(
    world: &mut WebWorld,
    line: String,
    which: String,
    name: String,
) {
    assert_eq!(
        attribute_of(&flag_on(world, &line, &which), "alt").await,
        Some(name)
    );
}

async fn colour_of(found: &Locator) -> String {
    found
        .evaluate::<String, ()>("(element) => getComputedStyle(element).color", None)
        .await
        .unwrap_or_else(|failure| panic!("Its colour could not be read: {failure}"))
}

// Drawn in another colour than the name, which on the panel is lighter: the name is in the
// panel's ink, which is as dark as the page has.
#[then(
    regex = r"^what the (first|second) line of the (first|second|third) game represents is lighter than its name$"
)]
async fn what_the_line_of_the_game_represents_is_lighter_than_its_name(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    let found = line_of(world, &line, &which);
    assert_ne!(
        colour_of(&found.locator(".game-representing")).await,
        colour_of(&found.locator(".game-name")).await
    );
}

// Beside a game ------------------------------------------------------------------------------

async fn maybe_box_of(found: &Locator) -> Option<BoundingBox> {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
}

#[then(regex = r#"^the (first|second) line of the (first|second|third) game is beside "(.*)"$"#)]
async fn the_line_of_the_game_is_beside(
    world: &mut WebWorld,
    line: String,
    which: String,
    words: String,
) {
    // Found by where it is laid out rather than by what it is, since what is beside a line
    // differs from one list of games to another: the competition beside the winner on a
    // tournament's page, how long ago on a block's order of play.
    let top = maybe_box_of(&line_of(world, &line, &which))
        .await
        .unwrap_or_else(|| panic!("The {line} line is not shown."))
        .y;
    let besides = game_at(world, &which)
        .locator(".game-beside")
        .all()
        .await
        .unwrap_or_else(|failure| panic!("What is beside it could not be found: {failure}"));
    let mut found = None;
    for each in &besides {
        if maybe_box_of(each)
            .await
            .is_some_and(|drawn| (drawn.y - top).abs() < 4.0)
        {
            found = Some(each);
            break;
        }
    }
    let beside = found.unwrap_or_else(|| panic!("Nothing is beside the {line} line."));
    assert_eq!(text_of(beside).await, words);
}

#[then(regex = r#"^the (first|second|third) game was added "(.*)" ago$"#)]
async fn the_nth_game_was_added_ago(world: &mut WebWorld, which: String, ago: String) {
    assert_eq!(
        text_of(&game_at(world, &which).locator(".game-ago")).await,
        ago
    );
}

async fn box_of(found: &Locator) -> BoundingBox {
    maybe_box_of(found).await.expect("It is not on the page.")
}

#[then(regex = r"^the competition of the (first|second|third) game is to the right of its winner$")]
async fn the_competition_of_the_nth_game_is_to_the_right_of_its_winner(
    world: &mut WebWorld,
    which: String,
) {
    let winner = box_of(&line_of(world, "first", &which).locator(".game-score")).await;
    let competition = box_of(&game_at(world, &which).locator(".game-competition a")).await;
    assert!(
        competition.x >= winner.x + winner.width && competition.y < winner.y + winner.height,
        "It starts {} across and {} down.",
        competition.x,
        competition.y
    );
}

#[then(regex = r"^the competition of the (first|second|third) game is beneath its loser$")]
async fn the_competition_of_the_nth_game_is_beneath_its_loser(world: &mut WebWorld, which: String) {
    let loser = box_of(&line_of(world, "second", &which)).await;
    let competition = box_of(&game_at(world, &which).locator(".game-competition")).await;
    assert!(
        competition.y >= loser.y + loser.height,
        "It starts {} pixels down.",
        competition.y
    );
}

// A competition's page is headed by the tournament's name, a first-level heading said aloud and
// not seen, and the competition's name beneath it, the second.
#[then(expr = "the competition is headed {string}")]
async fn the_competition_is_headed(world: &mut WebWorld, name: String) {
    let heading = world.page().locator("main h2").first();
    heading
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The competition has no heading: {failure}"));
    let said = heading
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(said.trim(), name);
}

// Its words ----------------------------------------------------------------------------------

// The tournament's own words are left out, on its page, its players' page, a player's and a
// block's alike: its name, its players' names, their initials and what they represent, its
// competitions' names and the scores, which are what whoever entered them typed, and the day a
// game was added, which is numbers and a month the browser names.
#[then("every word in the page's content but the tournament's own is in the test locale")]
async fn every_word_in_the_pages_content_but_the_tournaments_own_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let stray = unmarked_within(
        world,
        "main",
        &[
            "main h1",
            // The competition's name, as the tournament's is, and the script that shows the
            // print button, which is not words.
            ".competition-heading h2",
            "main script",
            ".game-name",
            ".game-representing",
            ".game-score",
            ".game-competition",
            ".game-day",
            ".player-name",
            ".player-representing",
            ".player-game-opponent",
            ".player-competition",
            ".block-grid-initials",
            ".block-grid-points",
            ".swiss-result-opponent",
            ".team-summary-team",
            ".team-summary-corner",
            ".test-team",
            ".test-side",
            ".test-score",
            ".players-team-name",
            ".player-game-team",
            ".rankings-tournament",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its name on one line$"
)]
async fn the_line_of_the_game_has_its_name_on_one_line(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_on_one_line(
        &line_of(world, &line, &which).locator(".game-name"),
        "The name",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its meta-data on one line$"
)]
async fn the_line_of_the_game_has_its_meta_data_on_one_line(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_on_one_line(
        &line_of(world, &line, &which).locator(".game-representing"),
        "What they represent",
    )
    .await;
    assert_beside(
        &line_of(world, &line, &which).locator(".game-flag"),
        &line_of(world, &line, &which).locator(".game-representing"),
        "Their flag",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its meta-data below its name$"
)]
async fn the_line_of_the_game_has_its_meta_data_below_its_name(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_below(
        &line_of(world, &line, &which).locator(".game-meta-data"),
        &line_of(world, &line, &which).locator(".game-name"),
        "The meta-data",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its meta-data beside its name$"
)]
async fn the_line_of_the_game_has_its_meta_data_beside_its_name(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_beside(
        &line_of(world, &line, &which).locator(".game-meta-data"),
        &line_of(world, &line, &which).locator(".game-name"),
        "The meta-data",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its score beside the name$"
)]
async fn the_line_of_the_game_has_its_score_beside_the_name(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert_beside(
        &line_of(world, &line, &which).locator(".game-score"),
        &line_of(world, &line, &which).locator(".game-name"),
        "The score",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its (name|score) struck through$"
)]
async fn the_line_of_the_game_has_its_part_struck_through(
    world: &mut WebWorld,
    line: String,
    which: String,
    part: String,
) {
    assert!(
        is_struck_through(&line_of(world, &line, &which).locator(format!(".game-{part}"))).await,
        "The {part} is not struck through."
    );
}

#[then(
    regex = r"^the (first|second) line of the (first|second|third) game has its meta-data struck through$"
)]
async fn the_line_of_the_game_has_its_meta_data_struck_through(
    world: &mut WebWorld,
    line: String,
    which: String,
) {
    assert!(
        is_meta_data_struck_through(&line_of(world, &line, &which).locator(".game-meta-data"))
            .await,
        "The meta-data is not struck through."
    );
}
