//! A block's grid on its page, and the views a block offers, in a real browser.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
//!
//! A cell is found as a reader finds it: along the row of one player to the column of the other.
//! A row's heading and the corner above the rows' headings are each the first cell of their line,
//! so the column a player is in is the same place along their row.
use cucumber::{given, then, when};
use playwright_rs::protocol::FilterOptions;
use playwright_rs::{AriaRole, Locator};
use serde::Deserialize;

use crate::support::headings::{heading_of, lines_of};
use crate::support::matching::{exact_role, exactly};
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::page_reads::nth;
use crate::support::pages::loaded;
use crate::support::placed::{assert_above, assert_below, assert_beside, assert_on_one_line};
use crate::support::struck_through::{
    is_meta_data_struck_through, is_struck_through, is_underlined,
};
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

fn grid_of(world: &WebWorld) -> Locator {
    world.page().locator("main .block-grid")
}

fn rows(world: &WebWorld) -> Locator {
    grid_of(world).locator("tbody > tr")
}

fn column_headings(world: &WebWorld) -> Locator {
    grid_of(world).locator("thead .block-grid-initials")
}

fn total_headings(world: &WebWorld) -> Locator {
    grid_of(world).locator("thead .block-grid-total-heading")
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
                .locator(format!(".player-name >> {}", exactly(name))),
        ),
    )
}

/// Where `name` is along every line of the grid: their column's place among the players', and
/// one more along a line, past the row's heading.
///
/// # Panics
///
/// Where `name` has no column.
async fn column_of(world: &WebWorld, name: &str) -> i32 {
    let names = column_headings(world)
        .locator(".visually-hidden")
        .all_text_contents()
        .await
        .expect("the columns read");
    let at = names
        .iter()
        .position(|each| each == name)
        .unwrap_or_else(|| panic!("{name} has no column."));
    i32::try_from(at + 1).expect("a small number")
}

async fn cell_where(world: &WebWorld, player: &str, opponent: &str) -> Locator {
    row_of(world, player)
        .locator(":scope > th, :scope > td")
        .nth(column_of(world, opponent).await)
}

async fn score_where(world: &WebWorld, which: &str, player: &str, opponent: &str) -> Locator {
    cell_where(world, player, opponent)
        .await
        .locator(".block-grid-score")
        .nth(place_of(which))
}

async fn background_of(found: &Locator) -> String {
    found
        .evaluate(
            "(element) => getComputedStyle(element).backgroundColor",
            None::<()>,
        )
        .await
        .expect("the background read")
}

/// Whether the classes of `found` hold `class` as a word.
async fn has_class(found: &Locator, class: &str) -> bool {
    let classes = found
        .get_attribute("class")
        .await
        .expect("the classes read")
        .unwrap_or_default();
    regex::Regex::new(&format!(r"\b{}\b", regex::escape(class)))
        .expect("the pattern")
        .is_match(&classes)
}

#[when(expr = "the name of {string} in the grid is pressed")]
async fn the_name_of_in_the_grid_is_pressed(world: &mut WebWorld, name: String) {
    // A block's grid or a knockout's, whichever the page draws.
    world
        .page()
        .locator("main :is(.block-grid, .knockout) .player-name")
        .filter(FilterOptions::default().has_text(name.as_str()))
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    loaded(world).await;
}

// Its rows ------------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) row of the grid is "(.*)"$"#)]
async fn the_nth_row_of_the_grid_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        said(&rows(world).nth(place_of(&which)).locator(".player-name")).await,
        name
    );
}

#[then(expr = "the row of {string} in the grid says they represent {string}")]
async fn the_row_of_in_the_grid_says_they_represent(
    world: &mut WebWorld,
    name: String,
    representing: String,
) {
    assert_eq!(
        said(&row_of(world, &name).locator(".player-representing")).await,
        format!("({representing})")
    );
}

#[then(regex = r#"^the row of "(.*)" in the grid (does not say|says) they have withdrawn$"#)]
async fn the_row_of_in_the_grid_says_they_have_withdrawn(
    world: &mut WebWorld,
    name: String,
    says: String,
) {
    assert_eq!(
        row_of(world, &name)
            .locator(".block-grid-withdrawn")
            .count()
            .await
            .expect("the marks counted"),
        usize::from(says == "says")
    );
}

// Its columns ---------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third) column of the grid is headed "(.*)"$"#)]
async fn the_nth_column_of_the_grid_is_headed(
    world: &mut WebWorld,
    which: String,
    initials: String,
) {
    assert_eq!(
        said(
            &column_headings(world)
                .nth(place_of(&which))
                .locator("[aria-hidden='true']")
        )
        .await,
        initials
    );
}

// Named as whatever reads the page aloud names it.
#[then(regex = r#"^the (first|second|third) column of the grid is named "(.*)"$"#)]
async fn the_nth_column_of_the_grid_is_named(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        column_headings(world)
            .nth(place_of(&which))
            .and_(
                &world
                    .page()
                    .get_by_role(AriaRole::Columnheader, Some(exact_role(&name)),)
            )
            .count()
            .await
            .expect("the columns counted"),
        1,
        "The column is not named {name}."
    );
}

// Its cells -----------------------------------------------------------------------------------

#[then(expr = "the cell where {string} meets {string} is blacked out")]
async fn the_cell_where_meets_is_blacked_out(
    world: &mut WebWorld,
    player: String,
    opponent: String,
) {
    let cell = cell_where(world, &player, &opponent).await;
    assert!(
        has_class(&cell, "block-grid-self").await,
        "The cell is not blacked out."
    );
    // Filled, where the row's heading beside it is not.
    assert_ne!(
        background_of(&cell).await,
        background_of(&row_of(world, &player).locator(".block-grid-player")).await,
        "The cell is the colour of the cells beside it."
    );
}

#[then(expr = "the cell where {string} meets {string} is empty")]
async fn the_cell_where_meets_is_empty(world: &mut WebWorld, player: String, opponent: String) {
    assert_eq!(
        cell_where(world, &player, &opponent)
            .await
            .locator(".block-grid-score")
            .count()
            .await
            .expect("the scores counted"),
        0
    );
}

#[then(regex = r#"^the (first|second|third) score where "(.*)" meets "(.*)" is "(.*)"$"#)]
async fn the_nth_score_where_meets_is(
    world: &mut WebWorld,
    which: String,
    player: String,
    opponent: String,
    score: String,
) {
    assert_eq!(
        said(
            &score_where(world, &which, &player, &opponent)
                .await
                .locator(".block-grid-points")
        )
        .await,
        score
    );
}

// Marked by more than colour: by a word said aloud, which is the result's, and by a weight or
// slant, which no other result has.
#[then(
    regex = r#"^the (first|second|third) score where "(.*)" meets "(.*)" is (not )?marked as withdrawn$"#
)]
async fn the_nth_score_where_meets_is_marked_as_withdrawn(
    world: &mut WebWorld,
    which: String,
    player: String,
    opponent: String,
    not: String,
) {
    let score = score_where(world, &which, &player, &opponent).await;
    assert_eq!(
        score
            .get_attribute("data-withdrawn")
            .await
            .expect("the score read")
            .is_some(),
        not.is_empty()
    );
}

#[then(regex = r#"^the name of "(.*)" in the grid is underlined$"#)]
async fn the_name_of_in_the_grid_is_underlined(world: &mut WebWorld, name: String) {
    assert!(
        is_underlined(&row_of(world, &name).locator(".player-name")).await,
        "The name is not underlined."
    );
}

#[then(regex = r#"^the name of "(.*)" in the grid is (not )?struck through$"#)]
async fn the_name_of_in_the_grid_is_struck_through(
    world: &mut WebWorld,
    name: String,
    not: String,
) {
    assert_eq!(
        is_struck_through(&row_of(world, &name).locator(".player-name")).await,
        not.is_empty()
    );
}

#[then(regex = r#"^the (first|second|third) score where "(.*)" meets "(.*)" is struck through$"#)]
async fn the_nth_score_where_meets_is_struck_through(
    world: &mut WebWorld,
    which: String,
    player: String,
    opponent: String,
) {
    let score = score_where(world, &which, &player, &opponent).await;
    assert!(
        is_struck_through(&score).await,
        "The score is not struck through."
    );
}

#[then(
    regex = r#"^the (first|second|third) score where "(.*)" meets "(.*)" is marked as (won|lost|drawn)$"#
)]
async fn the_nth_score_where_meets_is_marked_as(
    world: &mut WebWorld,
    which: String,
    player: String,
    opponent: String,
    result: String,
) {
    let score = score_where(world, &which, &player, &opponent).await;
    assert!(
        has_class(&score, &format!("block-grid-{result}")).await,
        "The score is not marked as {result}."
    );
    assert_ne!(
        said(&score.locator(".visually-hidden")).await,
        "",
        "Nothing is said aloud of the result."
    );
}

// Its places ----------------------------------------------------------------------------------

#[then(expr = "the place column of the grid is headed {string}")]
async fn the_place_column_of_the_grid_is_headed(world: &mut WebWorld, heading: String) {
    assert_eq!(
        heading_of(&grid_of(world).locator("thead .block-grid-placing-heading")).await,
        heading
    );
}

#[then(expr = "the place of {string} in the grid is {string}")]
async fn the_place_of_in_the_grid_is(world: &mut WebWorld, name: String, place: String) {
    assert_eq!(
        said(&row_of(world, &name).locator(".block-grid-placing")).await,
        place
    );
}

// Its totals ----------------------------------------------------------------------------------

async fn total_headings_read(world: &WebWorld) -> Vec<String> {
    let mut headings = Vec::new();
    for each in total_headings(world).all().await.expect("the totals found") {
        headings.push(heading_of(&each).await);
    }
    headings
}

#[then(expr = "the grid has the column {string}")]
async fn the_grid_has_the_column(world: &mut WebWorld, heading: String) {
    let headings = total_headings_read(world).await;
    assert_eq!(
        headings.iter().filter(|each| **each == heading).count(),
        1,
        "The totals are headed {headings:?}."
    );
}

#[then(regex = r#"^the (first|second|third|fourth) total of the grid is headed "(.*)"$"#)]
async fn the_nth_total_of_the_grid_is_headed(world: &mut WebWorld, which: String, heading: String) {
    assert_eq!(
        heading_of(&total_headings(world).nth(place_of(&which))).await,
        heading
    );
}

#[then(regex = r"^the (first|second|third|fourth) total of the grid is headed in (\d+) lines?$")]
async fn the_nth_total_of_the_grid_is_headed_in_lines(
    world: &mut WebWorld,
    which: String,
    count: usize,
) {
    assert_eq!(
        lines_of(&total_headings(world).nth(place_of(&which)))
            .await
            .len(),
        count
    );
}

#[then(expr = "the grid has {int} totals")]
async fn the_grid_has_totals(world: &mut WebWorld, count: usize) {
    assert_eq!(
        total_headings(world)
            .count()
            .await
            .expect("the totals counted"),
        count
    );
}

#[then(expr = "the {string} of {string} in the grid are {string}")]
async fn the_of_in_the_grid_are(
    world: &mut WebWorld,
    heading: String,
    name: String,
    value: String,
) {
    let headings = total_headings_read(world).await;
    let at = headings
        .iter()
        .position(|each| *each == heading)
        .unwrap_or_else(|| panic!("The grid has no total headed {heading}."));
    assert_eq!(
        said(&nth(&row_of(world, &name).locator(".block-grid-total"), at)).await,
        value
    );
}

// What is carried forward ---------------------------------------------------------------------
//
// A carried column is headed with the total's words, shown, and named in full for whatever reads
// the page aloud, so its heading is read by what is shown and its name by its role.

fn carried_headings(world: &WebWorld) -> Locator {
    grid_of(world).locator("thead .block-grid-carried-heading")
}

fn carried_group(world: &WebWorld) -> Locator {
    grid_of(world).locator("thead .block-grid-carried-group")
}

fn shown_of(heading: &Locator) -> Locator {
    heading.locator("[aria-hidden='true']")
}

async fn carried_headings_read(world: &WebWorld) -> Vec<String> {
    let mut headings = Vec::new();
    for each in carried_headings(world)
        .all()
        .await
        .expect("the carried columns found")
    {
        headings.push(heading_of(&shown_of(&each)).await);
    }
    headings
}

// Where each of the headings found is along its row, in order.
async fn places_along(found: &Locator) -> Vec<i64> {
    let mut places = Vec::new();
    for each in found.all().await.expect("the headings found") {
        places.push(
            each.evaluate::<i64, ()>("(cell) => cell.cellIndex", None)
                .await
                .expect("the heading's place read"),
        );
    }
    places
}

#[then("the grid has no carry forward columns")]
async fn the_grid_has_no_carry_forward_columns(world: &mut WebWorld) {
    assert_eq!(
        carried_headings(world)
            .count()
            .await
            .expect("the carried columns counted"),
        0
    );
}

#[then(expr = "the grid has {int} carry forward columns")]
async fn the_grid_has_carry_forward_columns(world: &mut WebWorld, count: usize) {
    assert_eq!(
        carried_headings(world)
            .count()
            .await
            .expect("the carried columns counted"),
        count
    );
}

#[then(expr = "the carry forward columns of the grid are headed {string}")]
async fn the_carry_forward_columns_of_the_grid_are_headed(world: &mut WebWorld, heading: String) {
    assert_eq!(heading_of(&carried_group(world)).await, heading);
}

// Headed together: one heading, over every carried column and no other.
#[then("the heading of the carry forward spans every carry forward column of the grid")]
async fn the_heading_of_the_carry_forward_spans_every_column(world: &mut WebWorld) {
    let spans: usize = carried_group(world)
        .get_attribute("colspan")
        .await
        .expect("the heading read")
        .unwrap_or_default()
        .parse()
        .unwrap_or(1);
    assert_eq!(
        spans,
        carried_headings(world)
            .count()
            .await
            .expect("the carried columns counted"),
        "The heading spans {spans} columns."
    );
}

#[then(
    regex = r#"^the (first|second|third|fourth) carry forward column of the grid is headed "(.*)"$"#
)]
async fn the_nth_carry_forward_column_of_the_grid_is_headed(
    world: &mut WebWorld,
    which: String,
    heading: String,
) {
    assert_eq!(
        heading_of(&shown_of(&carried_headings(world).nth(place_of(&which)))).await,
        heading
    );
}

// A grid with no carried columns has none headed anything, which says nothing of the headings, so
// there must be some for the step to pass.
#[then(expr = "no carry forward column of the grid is headed {string}")]
async fn no_carry_forward_column_of_the_grid_is_headed(world: &mut WebWorld, heading: String) {
    let headings = carried_headings_read(world).await;
    assert!(!headings.is_empty(), "There are no carry forward columns.");
    assert!(
        !headings.contains(&heading),
        "The carry forward columns are headed {headings:?}."
    );
}

#[then(
    regex = r#"^the (first|second|third|fourth) carry forward column of the grid is named "(.*)"$"#
)]
async fn the_nth_carry_forward_column_of_the_grid_is_named(
    world: &mut WebWorld,
    which: String,
    name: String,
) {
    assert_eq!(
        carried_headings(world)
            .nth(place_of(&which))
            .and_(
                &world
                    .page()
                    .get_by_role(AriaRole::Columnheader, Some(exact_role(&name)))
            )
            .count()
            .await
            .expect("the columns counted"),
        1,
        "The column is not named {name}."
    );
}

#[then(
    regex = r"^the (first|second|third|fourth) carry forward column of the grid is headed in (\d+) lines?$"
)]
async fn the_nth_carry_forward_column_of_the_grid_is_headed_in_lines(
    world: &mut WebWorld,
    which: String,
    count: usize,
) {
    assert_eq!(
        lines_of(&shown_of(&carried_headings(world).nth(place_of(&which))))
            .await
            .len(),
        count
    );
}

#[then("the carry forward columns of the grid come after its players' columns")]
async fn the_carry_forward_columns_come_after_the_players(world: &mut WebWorld) {
    let players = places_along(&column_headings(world)).await;
    let carried = places_along(&carried_headings(world)).await;
    assert!(!carried.is_empty(), "There are no carry forward columns.");
    assert!(
        players.iter().max() < carried.iter().min(),
        "The players' columns are at {players:?} and the carried ones at {carried:?}."
    );
}

#[then("the carry forward columns of the grid come before its totals")]
async fn the_carry_forward_columns_come_before_the_totals(world: &mut WebWorld) {
    let carried = places_along(&carried_headings(world)).await;
    let totals = places_along(&total_headings(world)).await;
    assert!(!carried.is_empty(), "There are no carry forward columns.");
    assert!(
        carried.iter().max() < totals.iter().min(),
        "The carried columns are at {carried:?} and the totals at {totals:?}."
    );
}

#[then(expr = "the carried {string} of {string} in the grid are {string}")]
async fn the_carried_of_in_the_grid_are(
    world: &mut WebWorld,
    heading: String,
    name: String,
    value: String,
) {
    let headings = carried_headings_read(world).await;
    let at = headings
        .iter()
        .position(|each| *each == heading)
        .unwrap_or_else(|| panic!("The grid has no carried column headed {heading}."));
    assert_eq!(
        said(&nth(
            &row_of(world, &name).locator(".block-grid-carried"),
            at
        ))
        .await,
        value
    );
}

// Every carried cell of the row, so that one left plain among them is seen.
#[then(regex = r#"^the carry forward of "(.*)" in the grid is (not )?struck through$"#)]
async fn the_carry_forward_of_in_the_grid_is_struck_through(
    world: &mut WebWorld,
    name: String,
    not: String,
) {
    let cells = row_of(world, &name)
        .locator(".block-grid-carried")
        .all()
        .await
        .expect("the carried cells found");
    assert!(!cells.is_empty(), "{name} has no carried cells.");
    for cell in cells {
        assert_eq!(is_struck_through(&cell).await, not.is_empty());
    }
}

// Across a phone ------------------------------------------------------------------------------

#[then("the grid can be scrolled across")]
async fn the_grid_can_be_scrolled_across(world: &mut WebWorld) {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Scrolled {
        scroll_width: f64,
        client_width: f64,
    }
    // A block's grid or a knockout's, whichever the page draws.
    let scroller = world
        .page()
        .locator("main :is(.block-grid-scroll, .knockout-scroll)");
    // Read out in the page, since the element itself does not come back.
    let Scrolled {
        scroll_width,
        client_width,
    } = scroller
        .evaluate(
            "(element) => ({ scrollWidth: element.scrollWidth, clientWidth: element.clientWidth })",
            None::<()>,
        )
        .await
        .expect("the grid measured");
    assert!(
        scroll_width > client_width,
        "The grid is no wider than its place."
    );
    let overflow: String = scroller
        .evaluate(
            "(element) => getComputedStyle(element).overflowX",
            None::<()>,
        )
        .await
        .expect("the overflow read");
    assert!(
        overflow == "auto" || overflow == "scroll",
        "It overflows as {overflow}."
    );
}

// The views offered ---------------------------------------------------------------------------
//
// Said here for all three of a block's views, which offer the same three.

fn views_offered(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .competition-views .competition-view")
}

// The name is read as a pattern.
fn view_called(world: &WebWorld, name: &str) -> Locator {
    views_offered(world).locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{name}$"))
    ))
}

#[then(regex = r#"^the (first|second|third) view offered is "(.*)"$"#)]
async fn the_nth_view_offered_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        said(&views_offered(world).nth(place_of(&which))).await,
        name
    );
}

#[then(regex = r#"^the view "(.*)" is (not )?marked as the one being read$"#)]
async fn the_view_is_marked_as_the_one_being_read(world: &mut WebWorld, name: String, not: String) {
    assert_eq!(
        view_called(world, &name)
            .get_attribute("aria-current")
            .await
            .expect("the view read"),
        not.is_empty().then(|| "page".to_owned())
    );
}

#[given(expr = "the view {string} is pressed")]
#[when(expr = "the view {string} is pressed")]
async fn the_view_is_pressed(world: &mut WebWorld, name: String) {
    view_called(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The view {name} could not be pressed: {failure}"));
    loaded(world).await;
}

// The view chosen -----------------------------------------------------------------------------

#[then(regex = r"^the view chosen is kept in a cookie marked (Secure|HttpOnly)$")]
async fn the_view_chosen_is_kept_in_a_cookie_marked(world: &mut WebWorld, mark: String) {
    let cookie = world
        .context()
        .cookies(None)
        .await
        .expect("the cookies read")
        .into_iter()
        .find(|candidate| candidate.name == "blockView")
        .expect("No view was kept.");
    assert!(
        if mark == "Secure" {
            cookie.secure
        } else {
            cookie.http_only
        },
        "The cookie is not marked {mark}."
    );
}

// Said under the heading, in a paragraph of its own, so it is looked for there and not among the
// totals' "Net Hoops", which has the same word in it.
#[then(regex = r"^the competition says it is played to (\d+) hoops$")]
async fn the_competition_says_it_is_played_to_hoops(world: &mut WebWorld, hoops: String) {
    assert_eq!(
        said(&world.page().locator("main .competition-played-to")).await,
        format!("Played to {hoops} hoops")
    );
}

// Said beneath the results, in a paragraph of its own, as the number of hoops is.
#[then("the competition says it is played as Advantage Golf Croquet")]
async fn the_competition_says_it_is_played_as_advantage_golf_croquet(world: &mut WebWorld) {
    assert_eq!(
        said(&world.page().locator("main .competition-advantage")).await,
        "Played as Advantage Golf Croquet. Each score is a player's hoops as a percentage of their target (SF%), with their hoops and target beside it."
    );
}

#[then("the competition does not say it is played as Advantage Golf Croquet")]
async fn the_competition_does_not_say_it_is_played_as_advantage_golf_croquet(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator("main .competition-advantage")
            .count()
            .await
            .expect("the paragraphs counted"),
        0
    );
}

#[then("the competition does not say how many hoops it is played to")]
async fn the_competition_does_not_say_how_many_hoops_it_is_played_to(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator("main .competition-played-to")
            .count()
            .await
            .expect("the paragraphs counted"),
        0
    );
}

#[then(expr = "the row of {string} in the grid has its name on one line")]
async fn the_row_of_in_the_grid_has_its_name_on_one_line(world: &mut WebWorld, name: String) {
    assert_on_one_line(&row_of(world, &name).locator(".player-name"), "The name").await;
}

#[then(expr = "the row of {string} in the grid has its meta-data on one line")]
async fn the_row_of_in_the_grid_has_its_meta_data_on_one_line(world: &mut WebWorld, name: String) {
    let row = row_of(world, &name);
    assert_on_one_line(&row.locator(".player-representing"), "What they represent").await;
    assert_beside(
        &row.locator(".player-flag"),
        &row.locator(".player-representing"),
        "Their flag",
    )
    .await;
}

#[then(expr = "the row of {string} in the grid has its meta-data below its name")]
async fn the_row_of_in_the_grid_has_its_meta_data_below_its_name(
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

#[then(expr = "the row of {string} in the grid has its meta-data beside its name")]
async fn the_row_of_in_the_grid_has_its_meta_data_beside_its_name(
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
    expr = "the row of {string} in the grid has the mark that they have withdrawn above its meta-data"
)]
async fn the_row_of_in_the_grid_has_the_mark_that_they_have_withdrawn_above_its_meta_data(
    world: &mut WebWorld,
    name: String,
) {
    let row = row_of(world, &name);
    assert_above(
        &row.locator(".block-grid-withdrawn"),
        &row.locator(".player-meta-data"),
        "The mark",
    )
    .await;
}

#[then(
    regex = r#"^the row of "(.*)" in the grid (has|does not have) its meta-data struck through$"#
)]
async fn the_row_of_in_the_grid_has_its_meta_data_struck_through(
    world: &mut WebWorld,
    name: String,
    has: String,
) {
    assert_eq!(
        is_meta_data_struck_through(&row_of(world, &name).locator(".player-meta-data")).await,
        has == "has"
    );
}
