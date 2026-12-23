//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`: the
//! years, and how it is laid out.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::browsing::page_reads::nth;
use super::super::super::world::WebWorld;
use cucumber::then;
use playwright_rs::{BoundingBox, Locator};

use super::opening_and_doing::{YEARS_SHOWN, year_link};
use super::{headings, list, read, rows};

#[then(expr = "the year {int} is visible")]
async fn the_year_is_visible(world: &mut WebWorld, year: i32) {
    let count = read(
        year_link(world, year).count().await,
        "The years could not be read",
    );
    assert_eq!(count, 1);
}

#[then("no year is marked as chosen")]
async fn no_year_is_marked_as_chosen(world: &mut WebWorld) {
    assert!(
        read(
            world
                .page()
                .locator(format!("{YEARS_SHOWN} a"))
                .count()
                .await,
            "The years could not be read"
        ) > 0,
        "No year is offered."
    );
    let count = read(
        world
            .page()
            .locator("nav.years [aria-current]")
            .count()
            .await,
        "The years could not be read",
    );
    assert_eq!(count, 0);
}

#[then("no section bar is shown")]
async fn no_section_bar_is_shown(world: &mut WebWorld) {
    let count = read(
        world.page().locator(".site-sections").count().await,
        "The section bar could not be looked for",
    );
    assert_eq!(count, 0);
}

/// Where `found` is drawn, and how big it is.
///
/// # Panics
///
/// Where it is not on the page, or cannot be measured.
pub async fn box_of(found: &Locator) -> BoundingBox {
    read(found.bounding_box().await, "It could not be measured").expect("It is not on the page.")
}

async fn drawn_as(found: &Locator, property: &str) -> String {
    read(
        found
            .evaluate(
                "(element, name) => getComputedStyle(element).getPropertyValue(name)",
                property,
            )
            .await,
        &format!("Its {property} could not be read"),
    )
}

pub(super) fn secondary(world: &WebWorld) -> Locator {
    world.page().locator("nav.site-sections")
}

#[then(
    regex = r"^the column headings of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) are on the colour the secondary navigation is on$"
)]
async fn the_column_headings_are_on_the_colour_of_the_secondary_navigation(
    world: &mut WebWorld,
    name: String,
) {
    let bar = drawn_as(&secondary(world), "background-color").await;
    for heading in read(
        headings(world, &name).all().await,
        "The headings could not be read",
    ) {
        assert_eq!(drawn_as(&heading, "background-color").await, bar);
    }
}

#[then(
    regex = r"^the column headings of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) are in the colour the secondary navigation's words are in$"
)]
async fn the_column_headings_are_in_the_colour_of_the_secondary_navigations_words(
    world: &mut WebWorld,
    name: String,
) {
    let words = drawn_as(&secondary(world).locator("a").first(), "color").await;
    for heading in read(
        headings(world, &name).locator("a").all().await,
        "The headings could not be read",
    ) {
        assert_eq!(drawn_as(&heading, "color").await, words);
    }
}

async fn row_colour(world: &WebWorld, name: &str, which: &str) -> String {
    drawn_as(&nth(&rows(world, name), ordinal(which)), "background-color").await
}

#[then(
    regex = r"^the (second|third) of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is (not )?on the colour the first is on$"
)]
async fn the_nth_is_on_the_colour_the_first_is_on(
    world: &mut WebWorld,
    which: String,
    name: String,
    not: String,
) {
    let first = row_colour(world, &name, "first").await;
    let other = row_colour(world, &name, &which).await;
    assert_eq!(other == first, not.is_empty(), "Both are on {first}.");
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) have no lines between their cells$"
)]
async fn have_no_lines_between_their_cells(world: &mut WebWorld, name: String) {
    // Every side of every cell read at once, since one question of the page for each would take
    // longer than a step is given on a busy machine.
    let cells = list(world, &name).locator("th, td");
    assert!(
        read(cells.count().await, "The cells could not be counted") > 0,
        "There are no cells."
    );
    let lined: Vec<String> = read(
        cells
            .evaluate_all(
                r#"(cells) => cells.flatMap((cell) =>
                  ["top", "right", "bottom", "left"].filter(
                    (side) => getComputedStyle(cell).getPropertyValue(`border-${side}-width`) !== "0px",
                  ),
                )"#,
                (),
            )
            .await,
        "The cells could not be read",
    );
    assert!(
        lined.is_empty(),
        "Cells have lines on their {}.",
        lined.join(", ")
    );
}
