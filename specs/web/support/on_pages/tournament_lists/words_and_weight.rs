//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`: its
//! words, and how heavy the row is set.

use super::super::super::browsing::evaluate_with::evaluate_with;
use super::super::super::locales::marks::unmarked_within;
use super::super::super::world::WebWorld;
use cucumber::then;
use serde_json::json;

use super::{list_named, read, rows};

// A tournament's name is what its manager called it, and its dates are numbers and the months the
// browser names, so neither is in a catalogue to be marked. Nor is a region's name, which is kept
// as it was recorded.
#[then("every word in the page's content but the tournaments' own is in the test locale")]
async fn every_word_but_the_tournaments_own_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(
        world,
        "main",
        &[
            ".tournament-name",
            ".tournament-dates",
            r#"select[name="region"] option:not([value=""])"#,
            // The months of a year's page and the heading over a month's table are named by the
            // browser's own calendar, as the dates' months are.
            ".year-month-toggle",
            ".year-month-body h2",
            // A sport's code, as AC is, is a code and no word of any language.
            ".tournament-sport",
            // The script that follows a row's link is code, which is not read.
            "script",
            // What is said where scripting is off is in the page as text and not as markup, so a
            // page with scripting on holds it unread.
            "noscript",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}"
    );
}

// The weight of what the reader reads of the row, which is its dates and its name, as the browser
// works it out. Bold is 700 or more, which the weight of an ordinary row never reaches, so that a
// row is one or the other.
async fn weights_of(world: &WebWorld, tournament: &str, name: &str) -> Vec<f64> {
    let listed = list_named(name);
    let at = read(
        rows(world, name)
            .locator(".tournament-name")
            .all_text_contents()
            .await,
        "The names could not be read",
    )
    .iter()
    .position(|each| each == tournament)
    .unwrap_or_else(|| panic!("{tournament} is not in the {name}."));
    let selector = format!(r#"main section.tournament-list[data-list="{listed}"] tbody tr"#);
    // The selector and the position reach the page as data and are never spliced into code.
    evaluate_with(
        world.page(),
        r#"({ selector, at }) => [...document.querySelectorAll(selector)[at].querySelectorAll(".tournament-dates, .tournament-name")].map((element) => Number(getComputedStyle(element).fontWeight))"#,
        &json!({ "selector": selector, "at": at }),
    )
    .await
}

#[then(
    regex = r#"^"(.*)" is bold in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments)$"#
)]
async fn is_bold_in_the(world: &mut WebWorld, tournament: String, name: String) {
    let weights = weights_of(world, &tournament, &name).await;
    assert_eq!(weights.len(), 2);
    for weight in weights {
        assert!(weight >= 700.0, "{weight}");
    }
}

#[then(
    regex = r#"^"(.*)" is not bold in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn is_not_bold_in_the(world: &mut WebWorld, tournament: String, name: String) {
    let weights = weights_of(world, &tournament, &name).await;
    assert_eq!(weights.len(), 2);
    for weight in weights {
        assert!(weight < 700.0, "{weight}");
    }
}

// The filter's fields by what each is chosen by, as tall as the browser draws them. A field is a
// list or a day, whichever its name is for. Waited for first, as Playwright for JavaScript's
// boundingBox waits for its element, where playwright-rs's answers at once that there is none.
async fn filter_field_height(world: &WebWorld, field: &str) -> f64 {
    let found = world.page().locator(format!(
        r#".tournament-filter select[name="{field}"], .tournament-filter input[name="{field}"]"#
    ));
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The filter has no {field}: {failure}"));
    read(
        found.bounding_box().await,
        &format!("The filter's {field} could not be measured"),
    )
    .unwrap_or_else(|| panic!("The filter has no {field}."))
    .height
}

#[then(regex = r"^the filter's (country|region|sport|From|To) is at least (\d+) pixels tall$")]
async fn the_filters_field_is_at_least_pixels_tall(
    world: &mut WebWorld,
    field: String,
    least: f64,
) {
    let height = filter_field_height(world, &field.to_lowercase()).await;
    assert!(height >= least, "{height} is shorter.");
}

#[then(regex = r"^the filter's (From|To|sport|region) is as tall as its country$")]
async fn the_filters_field_is_as_tall_as_its_country(world: &mut WebWorld, field: String) {
    let one = filter_field_height(world, &field.to_lowercase()).await;
    let other = filter_field_height(world, "country").await;
    assert!(
        (one - other).abs() < 1.0,
        "{one} is not as tall as {other}."
    );
}
