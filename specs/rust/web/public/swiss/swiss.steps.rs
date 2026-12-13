//! A Swiss's grid and its summary, in a real browser. The TypeScript steps are
//! `specs/web/public/swiss/swiss.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
//!
//! Said here for a Swiss's grid and its summary alike, which are one table, the summary's without
//! its results. The views offered are said with a block's (block.steps.rs).
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use regex::Regex;

use crate::support::placed::{assert_above, assert_below, assert_beside, assert_on_one_line};
use crate::support::struck_through::{is_meta_data_struck_through, is_struck_through};
use crate::support::world::WebWorld;

const PLACES: [&str; 4] = ["first", "second", "third", "fourth"];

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
    world.page().locator("main .swiss-table")
}

fn rows(world: &WebWorld) -> Locator {
    table_of(world).locator("tbody > tr")
}

fn headings(world: &WebWorld) -> Locator {
    table_of(world).locator("thead .swiss-heading")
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

fn result_of(world: &WebWorld, which: &str, name: &str) -> Locator {
    row_of(world, name)
        .locator(".swiss-result")
        .nth(place_of(which))
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be counted: {failure}"))
}

#[when(expr = "the name of {string} in the Swiss is pressed")]
async fn the_name_of_in_the_swiss_is_pressed(world: &mut WebWorld, name: String) {
    row_of(world, &name)
        .locator(".player-name")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

// Its rows -----------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) row of the Swiss is "(.*)"$"#)]
async fn the_nth_row_of_the_swiss_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        said(&rows(world).nth(place_of(&which)).locator(".player-name")).await,
        name
    );
}

#[then(expr = "the row of {string} in the Swiss says they represent {string}")]
async fn the_row_of_in_the_swiss_says_they_represent(
    world: &mut WebWorld,
    name: String,
    representing: String,
) {
    assert_eq!(
        said(&row_of(world, &name).locator(".player-representing")).await,
        format!("({representing})")
    );
}

#[then(expr = "the row of {string} in the Swiss says they have withdrawn")]
async fn the_row_of_in_the_swiss_says_they_have_withdrawn(world: &mut WebWorld, name: String) {
    assert_eq!(
        count_of(&row_of(world, &name).locator(".swiss-withdrawn")).await,
        1
    );
}

#[then(regex = r#"^the name of "(.*)" in the Swiss is (not )?struck through$"#)]
async fn the_name_of_in_the_swiss_is_struck_through(
    world: &mut WebWorld,
    name: String,
    not: String,
) {
    assert_eq!(
        is_struck_through(&row_of(world, &name).locator(".player-name")).await,
        not.is_empty()
    );
}

// Its columns --------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third|fourth) column of the Swiss is headed "(.*)"$"#)]
async fn the_nth_column_of_the_swiss_is_headed(
    world: &mut WebWorld,
    which: String,
    heading: String,
) {
    assert_eq!(said(&headings(world).nth(place_of(&which))).await, heading);
}

#[then(expr = "the Swiss has {int} columns beside its players")]
async fn the_swiss_has_columns_beside_its_players(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(&headings(world)).await, count);
}

#[then(expr = "the {string} of {string} in the Swiss are {string}")]
async fn the_of_in_the_swiss_are(
    world: &mut WebWorld,
    heading: String,
    name: String,
    value: String,
) {
    let all: Vec<String> = headings(world)
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The headings could not be read: {failure}"))
        .iter()
        .map(|each| each.trim().to_owned())
        .collect();
    let at = all
        .iter()
        .position(|each| *each == heading)
        .unwrap_or_else(|| panic!("The Swiss has no column headed {heading}."));
    assert_eq!(
        said(
            &row_of(world, &name)
                .locator(".swiss-total")
                .nth(i32::try_from(at).expect("a small number"))
        )
        .await,
        value
    );
}

// Its results --------------------------------------------------------------------------------

// As it is shown: the opponent's short name and the margin.
#[then(regex = r#"^the (first|second|third) result of "(.*)" in the Swiss is "(.*)"$"#)]
async fn the_nth_result_of_in_the_swiss_is(
    world: &mut WebWorld,
    which: String,
    name: String,
    words: String,
) {
    let result = result_of(world, &which, &name);
    let opponent = said(&result.locator("[aria-hidden='true']")).await;
    let margin = said(&result.locator(".swiss-margin")).await;
    assert_eq!(format!("{opponent} {margin}"), words);
}

#[then(regex = r#"^the (first|second|third) result of "(.*)" in the Swiss names "(.*)" in full$"#)]
async fn the_nth_result_of_in_the_swiss_names_in_full(
    world: &mut WebWorld,
    which: String,
    name: String,
    opponent: String,
) {
    assert_eq!(
        said(&result_of(world, &which, &name).locator(".swiss-result-opponent .visually-hidden"))
            .await,
        opponent
    );
}

#[then(
    regex = r#"^the (first|second|third) result of "(.*)" in the Swiss is (not )?marked as withdrawn$"#
)]
async fn the_nth_result_of_in_the_swiss_is_marked_as_withdrawn(
    world: &mut WebWorld,
    which: String,
    name: String,
    not: String,
) {
    let withdrawn = result_of(world, &which, &name)
        .get_attribute("data-withdrawn")
        .await
        .unwrap_or_else(|failure| panic!("The result could not be read: {failure}"));
    assert_eq!(withdrawn.is_some(), not.is_empty());
}

#[then(regex = r#"^the (first|second|third) result of "(.*)" in the Swiss is struck through$"#)]
async fn the_nth_result_of_in_the_swiss_is_struck_through(
    world: &mut WebWorld,
    which: String,
    name: String,
) {
    assert!(
        is_struck_through(&result_of(world, &which, &name)).await,
        "The result is not struck through."
    );
}

#[then(
    regex = r#"^the (first|second|third) result of "(.*)" in the Swiss is marked as (won|lost|drawn)$"#
)]
async fn the_nth_result_of_in_the_swiss_is_marked_as(
    world: &mut WebWorld,
    which: String,
    name: String,
    result: String,
) {
    let classes = result_of(world, &which, &name)
        .get_attribute("class")
        .await
        .unwrap_or_else(|failure| panic!("The result could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        Regex::new(&format!(r"\bswiss-{result}\b"))
            .expect("the pattern")
            .is_match(&classes),
        "The result is drawn as {classes}."
    );
}

#[then(expr = "the row of {string} in the Swiss has its name on one line")]
async fn the_row_of_in_the_swiss_has_its_name_on_one_line(world: &mut WebWorld, name: String) {
    assert_on_one_line(&row_of(world, &name).locator(".player-name"), "The name").await;
}

#[then(expr = "the row of {string} in the Swiss has its meta-data on one line")]
async fn the_row_of_in_the_swiss_has_its_meta_data_on_one_line(world: &mut WebWorld, name: String) {
    let row = row_of(world, &name);
    assert_on_one_line(&row.locator(".player-representing"), "What they represent").await;
    assert_beside(
        &row.locator(".player-flag"),
        &row.locator(".player-representing"),
        "Their flag",
    )
    .await;
}

#[then(expr = "the row of {string} in the Swiss has its meta-data below its name")]
async fn the_row_of_in_the_swiss_has_its_meta_data_below_its_name(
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

#[then(expr = "the row of {string} in the Swiss has its meta-data beside its name")]
async fn the_row_of_in_the_swiss_has_its_meta_data_beside_its_name(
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
    expr = "the row of {string} in the Swiss has the mark that they have withdrawn above its meta-data"
)]
async fn the_row_of_in_the_swiss_has_the_mark_that_they_have_withdrawn_above_its_meta_data(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_above(
        &row.locator(".swiss-withdrawn"),
        &row.locator(".player-meta-data"),
        "The mark",
    )
    .await;
}

#[then(
    regex = r#"^the row of "(.*)" in the Swiss (has|does not have) its meta-data struck through$"#
)]
async fn the_row_of_in_the_swiss_has_its_meta_data_struck_through(
    world: &mut WebWorld,
    name: String,
    has: String,
) {
    assert_eq!(
        is_meta_data_struck_through(&row_of(world, &name).locator(".player-meta-data")).await,
        has == "has"
    );
}
