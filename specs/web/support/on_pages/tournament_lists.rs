//! What the pages that list a website's tournaments share, as their scenarios say it: the home
//! page's two lists (`home.feature`) and a year's (`year.feature`), each a table, narrowed together
//! by a filter, with the years there are tournaments in as the secondary navigation. Here rather
//! than beside either feature's steps because both say the same words, and two definitions of the
//! same words leave cucumber unable to choose between them.
//!
//! A list is named as a scenario names it, "recent results" or "year's tournaments", and every
//! step that names one names it from the same alternatives, written out in each step's pattern
//! since a pattern is a literal here and cannot be put together from parts.

// The steps, a module for each part.
mod its_rows;
mod opening_and_doing;
mod sorting_and_filter;
mod what_the_page_says;
mod words_and_weight;
mod years_and_layout;

pub use years_and_layout::box_of;

use std::time::{Duration, Instant};

use playwright_rs::{FilterOptions, Locator};
use serde_json::{Value, json};

use super::super::browsing::matching::escaped;
use super::super::world::WebWorld;

// The pages are drawn by the server, with no scripting, so what is read is there once the page
// has loaded: nothing here waits for it to be drawn again.

// Each list by the words a scenario names it by, and the name the page gives it.
fn list_named(name: &str) -> &'static str {
    match name {
        "recent results" => "recent",
        "upcoming tournaments" => "upcoming",
        "year's tournaments"
        | "days' tournaments"
        | "sport's tournaments"
        | "found tournaments" => "tournaments",
        "found competitions" => "competitions",
        // The tournaments a device has visited, which the home page lists
        // (visited_tournaments.feature).
        "visited tournaments" => "visited",
        _ => panic!("There is no list called the {name}."),
    }
}

/// The list a scenario names, as "recent results" or "year's tournaments", as the page draws it.
///
/// # Panics
///
/// Where there is no list called that, or the scenario has no browser.
pub fn list(world: &WebWorld, name: &str) -> Locator {
    world.page().locator(format!(
        r#"main section.tournament-list[data-list="{}"]"#,
        list_named(name)
    ))
}

/// The rows of the list a scenario names.
///
/// # Panics
///
/// Where there is no list called that, or the scenario has no browser.
pub fn rows(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator("tbody tr")
}

// A step's reading of the page, which fails with what could not be read.
fn read<T>(result: playwright_rs::Result<T>, what: &str) -> T {
    result.unwrap_or_else(|failure| panic!("{what}: {failure}"))
}

// The words exactly, rather than any row whose name holds them: "Open" is in every tournament's
// name in these scenarios. Written as Playwright reads a pattern in a selector, with the
// characters a pattern gives a meaning to escaped.
fn exactly(words: &str) -> String {
    format!("/^{}$/", escaped(words))
}

fn row_of(world: &WebWorld, name: &str, tournament: &str) -> Locator {
    rows(world, name).filter(FilterOptions::default().has(world.page().locator(format!(
        ".tournament-name >> internal:has-text={}",
        exactly(tournament)
    ))))
}

// Every cell of the heading row, the flags' among them, which has no heading.
fn headings(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator("thead tr > *")
}

// A column's heading by its words, which follow the arrow where it has one. The words are a
// pattern.
fn heading_of(world: &WebWorld, name: &str, column: &str) -> Locator {
    headings(world, name).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!("a >> internal:has-text=/{column}$/")),
        ),
    )
}

async fn words(heading: &Locator) -> String {
    let said = read(
        heading.text_content().await,
        "The heading could not be read",
    )
    .unwrap_or_default();
    said.strip_prefix(['↑', '↓'])
        .unwrap_or(&said)
        .trim()
        .to_owned()
}

// Followed, and waited on until the page it leads to has loaded, so that the next step reads
// that page.
async fn follow(world: &WebWorld, link: &Locator) {
    read(link.click(None).await, "It would not be pressed");
    read(
        world.page().wait_for_load_state(None).await,
        "The page never loaded",
    );
    settled(world).await;
}

/// Waits until nothing on the page is busy. A month's table on a year's page is loaded or sorted
/// in place, without the page being loaded again, and is busy until its answer is in; more than
/// one can be at once, which is why this counts and does not wait for one element to go.
///
/// # Panics
///
/// Where the page cannot be asked, or the scenario has no browser.
pub async fn settled(world: &WebWorld) {
    let busy = world.page().locator(r#"[aria-busy="true"]"#);
    while read(
        busy.count().await,
        "The page could not be asked what is busy",
    ) > 0
    {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

// Pressed where the reader would press it, in the middle of what they can see, rather than on
// whatever element is there: a row's link reaches over the whole of it, so it is the link that is
// pressed wherever on the row that is, but for its flag's, which is above it. Waited on until the
// browser has left the page, since a press made with the mouse is not waited on as a link clicked
// is.
async fn press_at(world: &WebWorld, found: &Locator) {
    // Brought to the middle of the window first, where the pinned bar is not over it: where the
    // page was left depends on how long it is, and a press made at coordinates goes to whatever is
    // there, the bar included. Jumped to rather than scrolled to, so that it has stopped moving
    // when it is measured.
    read(
        found
            .evaluate::<Value>(
                r#"(element) => { element.scrollIntoView({ block: "center", behavior: "instant" }); }"#,
                (),
            )
            .await,
        "It could not be brought into view",
    );
    let place = box_of(found).await;
    let x = place.x + place.width / 2.0;
    let y = place.y + place.height / 2.0;
    // Something laid over it would take the press, so that is said, rather than left to show as a
    // page that never changed.
    let reached: bool = read(
        found
            .evaluate(
                "(element, at) => { const top = document.elementFromPoint(at.x, at.y); \
                 return top !== null && element.contains(top); }",
                json!({ "x": x, "y": y }),
            )
            .await,
        "The page could not be asked what is over it",
    );
    assert!(reached, "Something is over it, where it would be pressed.");
    let from = world.page().url();
    read(
        world.page().mouse().click(x, y, None).await,
        "It would not be pressed",
    );
    // As long as Playwright waits for a page by default, before saying the browser never left.
    let until = Instant::now() + Duration::from_secs(30);
    while world.page().url() == from {
        assert!(
            Instant::now() <= until,
            "The browser never left {from} when it was pressed."
        );
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    read(
        world.page().wait_for_load_state(None).await,
        "The page never loaded",
    );
}

// Opening it ---------------------------------------------------------------------------------

// What the reader does -----------------------------------------------------------------------

// What the page says -------------------------------------------------------------------------

// Its rows -----------------------------------------------------------------------------------

// Sorting ------------------------------------------------------------------------------------

// The filter ---------------------------------------------------------------------------------

// The years ----------------------------------------------------------------------------------

// How it is laid out -------------------------------------------------------------------------

// Its words ----------------------------------------------------------------------------------

// How heavy the row is set -------------------------------------------------------------------
