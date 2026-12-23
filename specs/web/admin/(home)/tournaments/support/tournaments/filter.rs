//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: the list and the filter
//! in the reader's language, and the filter.

use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::page_reads::{read, trimmed};
use crate::support::locales::marks::{none_stray, unmarked_within};
use crate::support::on_pages::pages::opened;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::Locator;

use super::{drop_down, equal, eventually};

// A tournament's name is what its manager called it, and its dates are numbers and the months the
// browser names, so neither is in a catalogue to be marked.
#[then("every word in the list but the tournaments' own is in the test locale")]
async fn every_word_in_the_list_but_the_tournaments_own_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let world = &*world;
    eventually(world, || async {
        let stray =
            unmarked_within(world, "main", &[".tournament-name", ".tournament-dates"]).await;
        none_stray(&stray, "the list")
    })
    .await;
}

// Each year is a number, whether it is a tab or a choice in the drop-down list, so the years are
// left out; what is left is what the list says while it selects none of them. Looked for in the
// list shown, which is only there once there are more years than fit, so that a bar with no list
// in it fails rather than passing on the copy it measures with.
#[then("every word in the years but the years themselves is in the test locale")]
async fn every_word_in_the_years_but_the_years_themselves_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let world = &*world;
    eventually(world, || async {
        if read(drop_down(world).count().await, "It could not be counted")? != 1 {
            return Err("No drop-down list of years is offered.".to_owned());
        }
        let stray = unmarked_within(world, "nav.years", &["a", r#"option:not([value=""])"#]).await;
        none_stray(&stray, "the years")
    })
    .await;
}

#[given(expr = "the admin is opened at {string}")]
#[when(expr = "the admin is opened at {string}")]
async fn the_admin_is_opened_at(world: &mut WebWorld, path: String) {
    opened(world, &path).await;
}

// By what each narrows by, whatever language its label is in, as the home page's filter is found.
fn filter_field(world: &WebWorld, field: &str) -> Locator {
    world
        .page()
        .locator(format!(r#"form.tournament-filter select[name="{field}"]"#))
}

// The words of what a list offers to choose, without the choice that is no choice at all.
async fn offered_in(world: &WebWorld, field: &str) -> Result<Vec<String>, String> {
    read(
        filter_field(world, field)
            .locator("option:not([value=''])")
            .all_text_contents()
            .await,
        "The filter could not be read",
    )
    .map(trimmed)
}

#[then(regex = r#"^the filter (offers|does not offer) "(.*)" as a (country|region|sport)$"#)]
async fn the_filter_offers_as_a(world: &mut WebWorld, does: String, choice: String, field: String) {
    let world = &*world;
    eventually(world, || async {
        if offered_in(world, &field).await?.contains(&choice) == (does == "offers") {
            Ok(())
        } else {
            Err(format!("The filter {does} {choice}."))
        }
    })
    .await;
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) country in the filter is "(.*)"$"#
)]
async fn the_country_in_the_filter_is(world: &mut WebWorld, which: String, country: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            offered_in(world, "country").await?.get(ordinal(&which)),
            Some(&country),
        )
    })
    .await;
}

#[then(regex = r"^the filter's country list has (\d+) lines? drawn in it$")]
async fn the_filters_country_list_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                filter_field(world, "country").locator("hr").count().await,
                "It could not be counted",
            )?,
            count,
        )
    })
    .await;
}

#[then("the filter offers no region")]
async fn the_filter_offers_no_region(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                filter_field(world, "region").count().await,
                "It could not be counted",
            )?,
            0,
        )
    })
    .await;
}

#[then("no filter is offered")]
async fn no_filter_is_offered(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                world.page().locator("form.tournament-filter").count().await,
                "It could not be counted",
            )?,
            0,
        )
    })
    .await;
}

#[then("the list says no tournament matches")]
async fn the_list_says_no_tournament_matches(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                world
                    .page()
                    .locator(".tournaments-none[data-unmatched]")
                    .count()
                    .await,
                "It could not be counted",
            )?,
            1,
        )
    })
    .await;
}

// The names of countries and sports are marked, and so are the filter's own words. A region is
// named as it was recorded and is in no catalogue, so none is left chosen for the filter to offer.
#[then("every word in the filter is in the test locale")]
async fn every_word_in_the_filter_is_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "form.tournament-filter", &[]).await;
        none_stray(&stray, "the filter")
    })
    .await;
}
