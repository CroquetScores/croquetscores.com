//! A player's page, drawn by the server with no scripting (`website_player.feature`): a table of
//! the tournaments they are in. The TypeScript steps are
//! `specs/web/public/website-player/websitePlayer.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use regex::Regex;

use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::world::WebWorld;

fn rows(world: &WebWorld) -> Locator {
    world.page().locator("main .player-tournaments tbody tr")
}

fn headings(world: &WebWorld) -> Locator {
    world.page().locator("main .player-tournaments th")
}

/// `words` written so that a pattern matches them as they are, escaping what JavaScript's
/// patterns read as more than itself, as the TypeScript steps escape it.
fn escaped(words: &str) -> String {
    let mut written = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            written.push('\\');
        }
        written.push(each);
    }
    written
}

fn exactly(words: &str) -> String {
    format!("^{}$", escaped(words))
}

/// A heading by its words, which an arrow may stand before when the table is sorted by it.
fn with_arrow(words: &str) -> String {
    format!(r"^[↑↓]?\s*{}$", escaped(words))
}

fn heading(world: &WebWorld, name: &str) -> Locator {
    headings(world).locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&with_arrow(name))
    ))
}

/// A row's two cells, the days it runs and then the tournament.
fn dates_of(one: &Locator) -> Locator {
    one.locator("td").nth(0)
}

fn tournament_of(one: &Locator) -> Locator {
    one.locator("td").nth(1)
}

fn row(world: &WebWorld, name: &str) -> Locator {
    rows(world).filter(FilterOptions::default().has(world.page().locator(format!(
        "td:nth-child(2) >> internal:has-text={}",
        pattern_in_selector(&exactly(name))
    ))))
}

const PLACE: [&str; 4] = ["first", "second", "third", "fourth"];

fn way_of(way: &str) -> &'static str {
    match way {
        "A to Z" | "oldest to newest" => "ascending",
        "Z to A" | "newest to oldest" => "descending",
        _ => panic!("There is no way called {way}."),
    }
}

async fn inner_text_of(found: &Locator) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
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

fn assert_matches(said: &str, pattern: &str) {
    assert!(
        Regex::new(pattern).expect("the pattern").is_match(said),
        "{said} does not match {pattern}."
    );
}

#[then(regex = r#"^the table's headings are "(.*)" and "(.*)"$"#)]
async fn the_tables_headings_are(world: &mut WebWorld, first: String, second: String) {
    let all = headings(world);
    assert_eq!(count_of(&all).await, 2);
    assert_matches(&inner_text_of(&all.nth(0)).await, &with_arrow(&first));
    assert_matches(&inner_text_of(&all.nth(1)).await, &with_arrow(&second));
}

#[then(regex = r#"^the (first|second|third|fourth) row is "(.*)"$"#)]
async fn the_nth_row_is(world: &mut WebWorld, which: String, name: String) {
    let at = PLACE
        .iter()
        .position(|place| *place == which)
        .unwrap_or_else(|| panic!("There is no {which} place."));
    assert_eq!(
        inner_text_of(&tournament_of(
            &rows(world).nth(i32::try_from(at).expect("a small number"))
        ))
        .await,
        name
    );
}

#[then(regex = r#"^the first row is dated "(.*)"$"#)]
async fn the_first_row_is_dated(world: &mut WebWorld, dates: String) {
    assert_eq!(inner_text_of(&dates_of(&rows(world).first())).await, dates);
}

// The lines the words of a cell are drawn on. A range is drawn as a box for each piece of what is
// in it, so the boxes are not the lines, and the boxes of one line are counted as one: a box
// begins another line when it begins beneath the bottom of the line so far.
#[then("the dates of the first row are on one line")]
async fn the_dates_of_the_first_row_are_on_one_line(world: &mut WebWorld) {
    let lines: u32 = dates_of(&rows(world).first())
        .evaluate::<u32, ()>(
            r"(cell) => {
              const words = cell.ownerDocument.createRange();
              words.selectNodeContents(cell);
              const boxes = Array.from(words.getClientRects()).sort(
                (one, other) => one.top - other.top,
              );
              let count = 0;
              let bottom = -Infinity;
              for (const box of boxes) {
                if (box.top >= bottom - 1) count++;
                bottom = Math.max(bottom, box.bottom);
              }
              return count;
            }",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The dates could not be measured: {failure}"));
    assert_eq!(lines, 1);
}

#[then(regex = r#"^there (is|is not) a row of "(.*)"$"#)]
async fn there_is_a_row_of(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        count_of(&row(world, &name)).await,
        usize::from(which == "is")
    );
}

#[then(regex = r"^the table has (\d+) rows?$")]
async fn the_table_has_rows(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(&rows(world)).await, count);
}

#[then(expr = "the first row says nothing but its dates and {string}")]
async fn the_first_row_says_nothing_but_its_dates_and(world: &mut WebWorld, name: String) {
    let first = rows(world).first();
    assert_eq!(count_of(&first.locator("td")).await, 2);
    assert_eq!(inner_text_of(&tournament_of(&first)).await, name);
    assert_ne!(inner_text_of(&dates_of(&first)).await, "");
}

#[then(expr = "the first row's tournament leads to {string}")]
async fn the_first_rows_tournament_leads_to(world: &mut WebWorld, path: String) {
    assert_eq!(
        attribute_of(&rows(world).first().locator("a"), "href").await,
        Some(path)
    );
}

/// Presses `link`, and waits for the page it leads to to load. Waited for as the press is made,
/// so that the page that loads is the one it leads to.
async fn pressed_and_arrived(world: &WebWorld, link: &Locator) {
    let page = world.page();
    let arrived = page
        .expect_event("load", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be watched: {failure}"));
    link.click(None)
        .await
        .unwrap_or_else(|failure| panic!("The link could not be pressed: {failure}"));
    arrived
        .wait()
        .await
        .unwrap_or_else(|failure| panic!("No page loaded: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("the tournament of the first row is pressed")]
async fn the_tournament_of_the_first_row_is_pressed(world: &mut WebWorld) {
    pressed_and_arrived(world, &rows(world).first().locator("a")).await;
}

#[given(expr = "the heading {string} is pressed")]
#[when(expr = "the heading {string} is pressed")]
async fn the_heading_is_pressed(world: &mut WebWorld, name: String) {
    pressed_and_arrived(world, &heading(world, &name).locator("a")).await;
}

#[then(expr = "the heading {string} leads to {string}")]
async fn the_heading_leads_to(world: &mut WebWorld, name: String, path: String) {
    assert_eq!(
        attribute_of(&heading(world, &name).locator("a"), "href").await,
        Some(path)
    );
}

#[then(
    regex = r#"^the table is sorted by "(.*)", from (A to Z|Z to A|oldest to newest|newest to oldest)$"#
)]
async fn the_table_is_sorted_by(world: &mut WebWorld, name: String, way: String) {
    let sorted = heading(world, &name);
    assert_eq!(count_of(&sorted).await, 1, "{name} is not a heading.");
    assert_eq!(
        attribute_of(&sorted, "aria-sort").await.as_deref(),
        Some(way_of(&way))
    );
    // The only one of them that is.
    assert_eq!(
        count_of(
            &world
                .page()
                .locator("main .player-tournaments th[aria-sort]")
        )
        .await,
        1
    );
}

#[then("every word in the page's content but the names is in the test locale")]
async fn every_word_in_the_pages_content_but_the_names_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(
        world,
        "main",
        &[
            "h1",
            ".player-tournaments td a",
            ".player-tournaments td.tournament-dates",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}

/// The weight of what the reader reads of the row, which is its dates and the tournament's name,
/// as the browser works it out. Bold is 700 or more, which the weight of an ordinary row never
/// reaches.
async fn weights_of_row(world: &WebWorld, tournament: &str) -> Vec<f64> {
    let at = rows(world)
        .locator("td:nth-child(2)")
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be read: {failure}"))
        .iter()
        .position(|each| each == tournament)
        .unwrap_or_else(|| panic!("{tournament} is not a row."));
    world
        .page()
        .evaluate(
            r#"(at) => [
              ...document
                .querySelectorAll("main .player-tournaments tbody tr")
                [at].querySelectorAll("td, td a"),
            ].map((element) => Number(getComputedStyle(element).fontWeight))"#,
            Some(&at),
        )
        .await
        .unwrap_or_else(|failure| panic!("The row could not be read: {failure}"))
}

#[then(expr = "the row of {string} is bold")]
async fn the_row_of_is_bold(world: &mut WebWorld, name: String) {
    let weights = weights_of_row(world, &name).await;
    assert!(!weights.is_empty(), "{name} has nothing to weigh.");
    for weight in weights {
        assert!(weight >= 700.0, "{weight}");
    }
}

#[then(expr = "the row of {string} is not bold")]
async fn the_row_of_is_not_bold(world: &mut WebWorld, name: String) {
    let weights = weights_of_row(world, &name).await;
    assert!(!weights.is_empty(), "{name} has nothing to weigh.");
    for weight in weights {
        assert!(weight < 700.0, "{weight}");
    }
}
