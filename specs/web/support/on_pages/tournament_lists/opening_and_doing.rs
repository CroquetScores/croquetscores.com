//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`:
//! opening it, and what the reader does.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::browsing::page_reads::nth;
use super::super::super::world::WebWorld;
use cucumber::{given, when};
use playwright_rs::{FilterOptions, Locator, SelectOption};

use super::{exactly, follow, heading_of, headings, press_at, read, row_of};

#[when("the page is opened again at its address")]
async fn the_page_is_opened_again_at_its_address(world: &mut WebWorld) {
    let address = world.page().url();
    read(
        world.page().goto(&address, None).await,
        "The page would not open again",
    );
}

#[given(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
#[when(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
async fn the_column_is_pressed(world: &mut WebWorld, column: String, name: String) {
    follow(world, &heading_of(world, &name, &column).locator("a")).await;
}

#[when(
    regex = r"^the (first|second|third|fourth) column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"
)]
async fn the_nth_column_is_pressed(world: &mut WebWorld, which: String, name: String) {
    follow(
        world,
        &nth(&headings(world, &name), ordinal(&which)).locator("a"),
    )
    .await;
}

// The parts of a row a reader can press, by what a scenario calls them.
pub(super) fn part(name: &str) -> &'static str {
    match name {
        "date" => ".tournament-dates",
        "name" => ".tournament-name",
        "flag" => ".tournament-flag img",
        _ => panic!("A row has no part called its {name}."),
    }
}

#[given(
    regex = r#"^the (date|name|flag) of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
#[when(
    regex = r#"^the (date|name|flag) of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
async fn the_part_of_is_pressed(
    world: &mut WebWorld,
    which: String,
    tournament: String,
    name: String,
) {
    press_at(
        world,
        &row_of(world, &name, &tournament).locator(part(&which)),
    )
    .await;
}

// The filter's lists by what each narrows by, whatever language its label is in.
pub(super) fn filter_field(world: &WebWorld, field: &str) -> Locator {
    world
        .page()
        .locator(format!(r#"form.tournament-filter select[name="{field}"]"#))
}

#[given(regex = r#"^"(.*)" is chosen as the (country|region|sport)$"#)]
#[when(regex = r#"^"(.*)" is chosen as the (country|region|sport)$"#)]
async fn is_chosen_as_the(world: &mut WebWorld, choice: String, field: String) {
    read(
        filter_field(world, &field)
            .select_option(SelectOption::Label(choice.clone()), None)
            .await,
        &format!("{choice} could not be chosen as the {field}"),
    );
}

pub(super) const YEARS_SHOWN: &str = "nav.years .years-row > ul";

#[given("the drop-down list of years is pressed")]
#[when("the drop-down list of years is pressed")]
async fn the_drop_down_list_of_years_is_pressed(world: &mut WebWorld) {
    read(
        world
            .page()
            .locator(format!("{YEARS_SHOWN} details > summary"))
            .filter(FilterOptions::default().visible(true))
            .click(None)
            .await,
        "The drop-down list of years would not be pressed",
    );
}

// Wherever the reader can see it: a tab, or in the drop-down list once it is open.
pub(super) fn year_link(world: &WebWorld, year: i32) -> Locator {
    world
        .page()
        .locator(format!(
            "{YEARS_SHOWN} a >> internal:has-text={}",
            exactly(&year.to_string())
        ))
        .filter(FilterOptions::default().visible(true))
}

#[when(expr = "the year {int} is pressed")]
async fn the_year_is_pressed(world: &mut WebWorld, year: i32) {
    follow(world, &year_link(world, year)).await;
}
