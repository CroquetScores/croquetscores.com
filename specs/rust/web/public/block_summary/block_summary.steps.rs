//! A block's summary on its page, in a real browser. The TypeScript steps are
//! `specs/web/public/block-summary/blockSummary.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again. The views it offers are said with the
//! grid's (`block.steps.rs`).
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::support::headings::{heading_of, lines_of};
use crate::support::placed::{assert_above, assert_below, assert_beside, assert_on_one_line};
use crate::support::struck_through::{is_meta_data_struck_through, is_struck_through};
use crate::support::world::WebWorld;

const PLACES: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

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

fn summary_of(world: &WebWorld) -> Locator {
    world.page().locator("main .block-summary")
}

fn rows(world: &WebWorld) -> Locator {
    summary_of(world).locator("tbody > tr")
}

fn headings(world: &WebWorld) -> Locator {
    summary_of(world).locator("thead .block-summary-heading")
}

/// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .expect("the text read")
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn row_of(world: &WebWorld, name: &str) -> Locator {
    rows(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(".player-name")
                .filter(FilterOptions::default().has_text(name)),
        ),
    )
}

#[when(expr = "the name of {string} in the summary is pressed")]
async fn the_name_of_in_the_summary_is_pressed(world: &mut WebWorld, name: String) {
    // A block's summary or a knockout's, whichever the page draws.
    world
        .page()
        .locator("main :is(.block-summary, .knockout-summary) .player-name")
        .filter(FilterOptions::default().has_text(name.as_str()))
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

// Its rows ------------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) row of the summary is "(.*)"$"#)]
async fn the_nth_row_of_the_summary_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        said(&rows(world).nth(place_of(&which)).locator(".player-name")).await,
        name
    );
}

#[then(expr = "the row of {string} in the summary says they represent {string}")]
async fn the_row_of_in_the_summary_says_they_represent(
    world: &mut WebWorld,
    name: String,
    representing: String,
) {
    assert_eq!(
        said(&row_of(world, &name).locator(".player-representing")).await,
        format!("({representing})")
    );
}

#[then(regex = r#"^the row of "(.*)" in the summary (does not say|says) they have withdrawn$"#)]
async fn the_row_of_in_the_summary_says_they_have_withdrawn(
    world: &mut WebWorld,
    name: String,
    says: String,
) {
    assert_eq!(
        row_of(world, &name)
            .locator(".block-summary-withdrawn")
            .count()
            .await
            .expect("the marks counted"),
        usize::from(says == "says")
    );
}

#[then(regex = r#"^the name of "(.*)" in the summary is (not )?struck through$"#)]
async fn the_name_of_in_the_summary_is_struck_through(
    world: &mut WebWorld,
    name: String,
    not: String,
) {
    assert_eq!(
        is_struck_through(&row_of(world, &name).locator(".player-name")).await,
        not.is_empty()
    );
}

// How a name breaks across lines --------------------------------------------------------------

// A space a line may break at is an ordinary one; a no-break space, which is what holds a name
// together, is not matched by a plain " ".
async fn breakable(found: &Locator) -> String {
    found
        .text_content()
        .await
        .expect("the name read")
        .unwrap_or_default()
}

#[then(regex = r#"^the name of "(.*)" in the summary has (\d+) places? to break a line$"#)]
async fn the_name_of_in_the_summary_has_places_to_break_a_line(
    world: &mut WebWorld,
    name: String,
    count: usize,
) {
    let text = breakable(&row_of(world, &name).locator(".player-name")).await;
    assert_eq!(text.matches(' ').count(), count, "The name is {text:?}.");
}

#[then(regex = r#"^the name of "(.*)" in the summary breaks after its ampersand$"#)]
async fn the_name_of_in_the_summary_breaks_after_its_ampersand(world: &mut WebWorld, name: String) {
    let text = breakable(&row_of(world, &name).locator(".player-name")).await;
    assert!(text.contains("& "), "{text:?} does not break after \"&\".");
}

// A word broken part-way along is drawn on two lines, so the box of its text has two tops where
// an unbroken one has one. The page is asked as a whole expression, since a function given as
// text is not called.
#[then("no word of any name in the summary is broken")]
async fn no_word_of_any_name_in_the_summary_is_broken(world: &mut WebWorld) {
    let broken: Vec<String> = world
        .page()
        .evaluate::<(), _>(
            r#"(() => {
              const split = [];
              for (const name of document.querySelectorAll("main .block-summary .player-name")) {
                const texts = document.createTreeWalker(name, NodeFilter.SHOW_TEXT);
                for (let at = texts.nextNode(); at !== null; at = texts.nextNode()) {
                  for (const word of (at.textContent ?? "").matchAll(/\S+/gu)) {
                    const range = document.createRange();
                    range.setStart(at, word.index);
                    range.setEnd(at, word.index + word[0].length);
                    const tops = new Set(
                      [...range.getClientRects()].map((box) => Math.round(box.top)),
                    );
                    if (tops.size > 1) split.push(word[0]);
                  }
                }
              }
              return split;
            })()"#,
            None,
        )
        .await
        .expect("the names measured");
    assert_eq!(broken, Vec::<String>::new());
}

#[then("the summary scrolls sideways")]
async fn the_summary_scrolls_sideways(world: &mut WebWorld) {
    let scrolls: bool = world
        .page()
        .evaluate::<(), _>(
            r#"(() => {
              const found = document.querySelector("main .block-summary-scroll");
              return found !== null && found.scrollWidth > found.clientWidth;
            })()"#,
            None,
        )
        .await
        .expect("the summary measured");
    assert!(
        scrolls,
        "The summary fits the window, so has no need to scroll."
    );
}

#[then("the page does not scroll sideways")]
async fn the_page_does_not_scroll_sideways(world: &mut WebWorld) {
    let fits: bool = world
        .page()
        .evaluate::<(), _>(
            "document.documentElement.scrollWidth <= document.documentElement.clientWidth",
            None,
        )
        .await
        .expect("the page measured");
    assert!(fits, "The page is wider than the screen.");
}

// Its columns ---------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third|fourth|fifth) column of the summary is headed "(.*)"$"#)]
async fn the_nth_column_of_the_summary_is_headed(
    world: &mut WebWorld,
    which: String,
    heading: String,
) {
    assert_eq!(
        heading_of(&headings(world).nth(place_of(&which))).await,
        heading
    );
}

#[then(
    regex = r"^the (first|second|third|fourth) column of the summary is headed in (\d+) lines?$"
)]
async fn the_nth_column_of_the_summary_is_headed_in_lines(
    world: &mut WebWorld,
    which: String,
    count: usize,
) {
    assert_eq!(
        lines_of(&headings(world).nth(place_of(&which))).await.len(),
        count
    );
}

#[then(expr = "the {string} of {string} in the summary are {string}")]
async fn the_of_in_the_summary_are(
    world: &mut WebWorld,
    heading: String,
    name: String,
    value: String,
) {
    let mut all = Vec::new();
    for each in headings(world).all().await.expect("the headings found") {
        all.push(heading_of(&each).await);
    }
    let at = all
        .iter()
        .position(|each| *each == heading)
        .unwrap_or_else(|| panic!("The summary has no column headed {heading}."));
    assert_eq!(
        said(
            &row_of(world, &name)
                .locator(".block-summary-total")
                .nth(i32::try_from(at).expect("a small number"))
        )
        .await,
        value
    );
}

#[then(expr = "the row of {string} in the summary has its name on one line")]
async fn the_row_of_in_the_summary_has_its_name_on_one_line(world: &mut WebWorld, name: String) {
    assert_on_one_line(&row_of(world, &name).locator(".player-name"), "The name").await;
}

#[then(expr = "the row of {string} in the summary has its meta-data on one line")]
async fn the_row_of_in_the_summary_has_its_meta_data_on_one_line(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_on_one_line(&row.locator(".player-representing"), "What they represent").await;
    assert_beside(
        &row.locator(".player-flag"),
        &row.locator(".player-representing"),
        "Their flag",
    )
    .await;
}

#[then(expr = "the row of {string} in the summary has its meta-data below its name")]
async fn the_row_of_in_the_summary_has_its_meta_data_below_its_name(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_below(
        &row.locator(".player-meta-data"),
        &row.locator(".player-name"),
        "The meta-data",
    )
    .await;
}

#[then(expr = "the row of {string} in the summary has its meta-data beside its name")]
async fn the_row_of_in_the_summary_has_its_meta_data_beside_its_name(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_beside(
        &row.locator(".player-meta-data"),
        &row.locator(".player-name"),
        "The meta-data",
    )
    .await;
}

#[then(
    expr = "the row of {string} in the summary has the mark that they have withdrawn above its meta-data"
)]
async fn the_row_of_in_the_summary_has_the_mark_that_they_have_withdrawn_above_its_meta_data(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_above(
        &row.locator(".block-summary-withdrawn"),
        &row.locator(".player-meta-data"),
        "The mark",
    )
    .await;
}

#[then(
    regex = r#"^the row of "(.*)" in the summary (has|does not have) its meta-data struck through$"#
)]
async fn the_row_of_in_the_summary_has_its_meta_data_struck_through(
    world: &mut WebWorld,
    name: String,
    has: String,
) {
    assert_eq!(
        is_meta_data_struck_through(&row_of(world, &name).locator(".player-meta-data")).await,
        has == "has"
    );
}
