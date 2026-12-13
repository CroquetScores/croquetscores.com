//! The months of a year's page, and what pressing one does. What the tournaments beneath a month
//! share with the other lists is said in `specs/web-units/support/tournamentLists.ts`, and opening
//! the page in `year.steps.rs` and `year_sport.steps.rs`. The TypeScript steps are
//! `specs/web/public/year-months/yearMonths.steps.ts`.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::protocol::{BoundingBox, FilterOptions};
use playwright_rs::{AriaRole, Locator};
use regex::Regex;
use serde_json::Value;
use tokio::sync::oneshot;
use url::Url;

use crate::support::browser::with_scripting;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::ordinals::ordinal;
use crate::support::server_error::{A_SERVER_ERROR, answer_next_get};
use crate::support::tournament_lists::settled;
use crate::support::world::WebWorld;

fn months(world: &WebWorld) -> Locator {
    world.page().locator("main .year-month")
}

/// `words` as a pattern that matches them whole and as they are, escaping what JavaScript's
/// patterns read as more than itself, as the TypeScript steps escape it.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    format!("^{escaped}$")
}

/// What within `found` says `pattern`, as Playwright's `hasText` reads a pattern.
fn having_text(found: &Locator, pattern: &str) -> Locator {
    found.locator(format!(
        "internal:has-text={}",
        pattern_in_selector(pattern)
    ))
}

fn month_named(world: &WebWorld, name: &str) -> Locator {
    months(world).filter(FilterOptions::default().has(having_text(
        &world.page().locator(".year-month-name"),
        &exactly(name),
    )))
}

fn nth(found: &Locator, at: usize) -> Locator {
    found.nth(i32::try_from(at).expect("a small number"))
}

/// What the server was asked for, by the page the scenario is reading: only a request for a
/// month's tournaments counts, and not the page itself.
#[derive(Clone, Default)]
struct AskedFor(Arc<Mutex<Vec<String>>>);

impl AskedFor {
    fn asked(&self) -> Vec<String> {
        self.0.lock().expect("what was asked for").clone()
    }
}

async fn press(world: &WebWorld, name: &str) {
    month_named(world, name)
        .locator(".year-month-toggle")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The month {name} could not be pressed: {failure}"));
    settled(world).await;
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

async fn maybe_box_of(found: &Locator) -> Option<BoundingBox> {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
}

#[given("scripting is on")]
async fn scripting_is_on(world: &mut WebWorld) {
    with_scripting(world, None).await;
    let asked = AskedFor::default();
    world.keep(asked.clone());
    let AskedFor(requests) = asked;
    let month = Regex::new(r"/months/\d{2}$").expect("the pattern");
    world
        .page()
        .on_request(move |request| {
            let requests = requests.clone();
            let month = month.clone();
            async move {
                if let Ok(at) = Url::parse(&request.url())
                    && month.is_match(at.path())
                {
                    requests
                        .lock()
                        .expect("what was asked for")
                        .push(at.path().to_owned());
                }
                Ok(())
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The browser could not be listened to: {failure}"));
}

// Said as a Given and as a When in the scenarios.
#[given(regex = r#"^the month "(.*)" is pressed$"#)]
#[when(regex = r#"^the month "(.*)" is pressed$"#)]
async fn the_month_is_pressed(world: &mut WebWorld, name: String) {
    press(world, &name).await;
}

#[given("every month of the year is pressed")]
#[when("every month of the year is pressed")]
async fn every_month_of_the_year_is_pressed(world: &mut WebWorld) {
    let count = count_of(&months(world)).await;
    for at in 0..count {
        nth(&months(world), at)
            .locator(".year-month-toggle")
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("A month could not be pressed: {failure}"));
        settled(world).await;
    }
}

#[given("the page has been marked")]
async fn the_page_has_been_marked(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<(), Value>("() => { window.marked = true; }", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be marked: {failure}"));
}

#[then("the page is the one that was marked")]
async fn the_page_is_the_one_that_was_marked(world: &mut WebWorld) {
    let marked: bool = world
        .page()
        .evaluate("() => window.marked === true", None::<&()>)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    assert!(marked, "The page was loaded again.");
}

#[then(regex = r"^the page is the year (\d+)'s$")]
async fn the_page_is_the_years(world: &mut WebWorld, year: String) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), format!("/{year}"));
}

#[then(regex = r"^the year has (\d+) months$")]
async fn the_year_has_months(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(&months(world)).await, count);
}

#[then(regex = r#"^the (first|twelfth) month of the year is "(.*)"$"#)]
async fn the_nth_month_of_the_year_is(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        text_of(&nth(&months(world), ordinal(&which)).locator(".year-month-name")).await,
        name
    );
}

#[then(regex = r#"^the month "(.*)" is (open|closed)$"#)]
async fn the_month_is_open_or_closed(world: &mut WebWorld, name: String, state: String) {
    let said = month_named(world, &name)
        .get_attribute("data-state")
        .await
        .unwrap_or_else(|failure| panic!("The month {name} could not be read: {failure}"));
    assert_eq!(said, Some(state));
}

#[then(regex = r"^(\d+) months are open$")]
async fn months_are_open(world: &mut WebWorld, count: usize) {
    assert_eq!(
        count_of(&months(world).and_(&world.page().locator("[data-state=open]"))).await,
        count
    );
}

#[then(regex = r#"^the month "(.*)" says there are none$"#)]
async fn the_month_says_there_are_none(world: &mut WebWorld, name: String) {
    assert_eq!(
        count_of(&month_named(world, &name).locator(".tournament-list-none")).await,
        1
    );
}

#[then("no month's tournaments have been asked for")]
async fn no_months_tournaments_have_been_asked_for(world: &mut WebWorld) {
    let asked = world
        .kept::<AskedFor>()
        .expect("Scripting was not switched on.")
        .asked();
    assert_eq!(asked, Vec::<String>::new());
}

#[then(regex = r"^(\d+) month's tournaments have been asked for$")]
async fn months_tournaments_have_been_asked_for(world: &mut WebWorld, count: usize) {
    let asked = world
        .kept::<AskedFor>()
        .expect("Scripting was not switched on.")
        .asked();
    assert_eq!(asked.len(), count, "{asked:?} were asked for.");
}

#[then(regex = r#"^the month "(.*)" is marked "(\+|-)"$"#)]
async fn the_month_is_marked(world: &mut WebWorld, name: String, mark: String) {
    assert_eq!(
        text_of(&month_named(world, &name).locator(".year-month-mark")).await,
        mark
    );
}

#[given(regex = r#"^the column "(.*)" of the month "(.*)" is pressed$"#)]
#[when(regex = r#"^the column "(.*)" of the month "(.*)" is pressed$"#)]
async fn the_column_of_the_month_is_pressed(world: &mut WebWorld, column: String, name: String) {
    having_text(
        &month_named(world, &name).locator("thead a"),
        &format!("{column}$"),
    )
    .click(None)
    .await
    .unwrap_or_else(|failure| panic!("The column {column} could not be pressed: {failure}"));
    settled(world).await;
}

#[then(regex = r#"^the (first|second|third) tournament of the month "(.*)" is "(.*)"$"#)]
async fn the_nth_tournament_of_the_month_is(
    world: &mut WebWorld,
    which: String,
    name: String,
    expected: String,
) {
    assert_eq!(
        text_of(&nth(
            &month_named(world, &name).locator("tbody tr .tournament-name"),
            ordinal(&which)
        ))
        .await,
        expected
    );
}

#[then(regex = r#"^the month "(.*)" has no other heading$"#)]
async fn the_month_has_no_other_heading(world: &mut WebWorld, name: String) {
    assert_eq!(
        count_of(&month_named(world, &name).get_by_role(AriaRole::Heading, None)).await,
        0
    );
}

/// Where the month's button ends and its table's column headings begin, in the page's own
/// pixels.
async fn edges(world: &WebWorld, name: &str) -> (f64, f64) {
    let month = month_named(world, name);
    let button = maybe_box_of(&month.locator(".year-month-toggle")).await;
    let headings = maybe_box_of(&month.locator("thead")).await;
    let (Some(button), Some(headings)) = (button, headings) else {
        panic!("The month is not open.");
    };
    (button.y + button.height, headings.y)
}

#[then(regex = r#"^the month "(.*)" touches its column headings$"#)]
async fn the_month_touches_its_column_headings(world: &mut WebWorld, name: String) {
    let (button_bottom, headings_top) = edges(world, &name).await;
    assert!(
        (headings_top - button_bottom).abs() <= 1.0,
        "There are {} pixels between them.",
        headings_top - button_bottom
    );
}

/// The look of a month: bar of a colour, without a line round it or rounded corners. Read from
/// the button as the browser draws it.
async fn style_of(found: &Locator, property: &str) -> String {
    found
        .evaluate::<String, &str>(
            "(element, name) => getComputedStyle(element).getPropertyValue(name)",
            Some(property),
        )
        .await
        .unwrap_or_else(|failure| panic!("Its {property} could not be read: {failure}"))
}

#[then(regex = r#"^the month "(.*)" is the colour of its column headings$"#)]
async fn the_month_is_the_colour_of_its_column_headings(world: &mut WebWorld, name: String) {
    let month = month_named(world, &name);
    assert_eq!(
        style_of(&month.locator(".year-month-toggle"), "background-color").await,
        style_of(&month.locator("thead th").first(), "background-color").await
    );
}

#[given(regex = r#"^the usual order of the month "(.*)" is pressed$"#)]
#[when(regex = r#"^the usual order of the month "(.*)" is pressed$"#)]
async fn the_usual_order_of_the_month_is_pressed(world: &mut WebWorld, name: String) {
    month_named(world, &name)
        .locator(".tournament-list-usual a")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The usual order could not be pressed: {failure}"));
    settled(world).await;
}

#[then(regex = r#"^the month "(.*)" has no border$"#)]
async fn the_month_has_no_border(world: &mut WebWorld, name: String) {
    let toggle = month_named(world, &name).locator(".year-month-toggle");
    for side in ["top", "right", "bottom", "left"] {
        assert_eq!(
            style_of(&toggle, &format!("border-{side}-width")).await,
            "0px",
            "There is a border on its {side}."
        );
    }
}

#[then(regex = r#"^the month "(.*)" has square corners$"#)]
async fn the_month_has_square_corners(world: &mut WebWorld, name: String) {
    let toggle = month_named(world, &name).locator(".year-month-toggle");
    for corner in ["top-left", "top-right", "bottom-right", "bottom-left"] {
        assert_eq!(
            style_of(&toggle, &format!("border-{corner}-radius")).await,
            "0px",
            "Its {corner} corner is rounded."
        );
    }
}

// Showing or hiding every month at once ------------------------------------------------------

fn all_of(world: &WebWorld) -> Locator {
    world.page().locator("main .year-months-all")
}

#[given("the way to show or hide all the months is pressed")]
#[when("the way to show or hide all the months is pressed")]
async fn the_way_to_show_or_hide_all_the_months_is_pressed(world: &mut WebWorld) {
    all_of(world).click(None).await.unwrap_or_else(|failure| {
        panic!("The way to show or hide them could not be pressed: {failure}")
    });
    settled(world).await;
}

#[then(regex = r#"^the way to show or hide all the months says "(Show all|Hide all)"$"#)]
async fn the_way_to_show_or_hide_all_the_months_says(world: &mut WebWorld, words: String) {
    assert_eq!(
        text_of(&all_of(world).locator(".year-months-all-words")).await,
        words
    );
}

#[then(regex = r#"^the way to show or hide all the months is marked "(\+|-)"$"#)]
async fn the_way_to_show_or_hide_all_the_months_is_marked(world: &mut WebWorld, mark: String) {
    assert_eq!(
        text_of(&all_of(world).locator(".year-month-mark")).await,
        mark
    );
}

#[then("the way to show all the months is beneath the heading")]
async fn the_way_to_show_all_the_months_is_beneath_the_heading(world: &mut WebWorld) {
    let heading = maybe_box_of(&world.page().locator("main h1")).await;
    let control = maybe_box_of(&all_of(world)).await;
    let (Some(heading), Some(control)) = (heading, control) else {
        panic!("It is not laid out.");
    };
    assert!(
        control.y >= heading.y + heading.height,
        "It starts {} pixels down, above the heading's end.",
        control.y
    );
}

#[then("the way to show all the months is above the first month")]
async fn the_way_to_show_all_the_months_is_above_the_first_month(world: &mut WebWorld) {
    let control = maybe_box_of(&all_of(world)).await;
    let first = maybe_box_of(&months(world).first()).await;
    let (Some(control), Some(first)) = (control, first) else {
        panic!("It is not laid out.");
    };
    assert!(
        control.y + control.height <= first.y,
        "It ends {} pixels down, beneath the first month's start.",
        control.y + control.height
    );
}

#[then("there is no way to show or hide all the months")]
async fn there_is_no_way_to_show_or_hide_all_the_months(world: &mut WebWorld) {
    assert_eq!(count_of(&all_of(world)).await, 0);
}

// Once only, and a moment late, so that it is the last of the months asked for when a sorting
// asks for them all, and no month loaded after it sets right what it left. The moment is counted
// from now, as the TypeScript steps count it.
#[given("the next asking for December is answered with a server error")]
async fn the_next_asking_for_december_is_answered_with_a_server_error(world: &mut WebWorld) {
    let (late, held_back) = oneshot::channel();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ = late.send(());
    });
    answer_next_get(
        world,
        Regex::new(r"/months/12(\?|$)").expect("the pattern"),
        A_SERVER_ERROR,
        Some(held_back),
    )
    .await;
}

#[then(regex = r#"^the month "(.*)" is at the top of the page$"#)]
async fn the_month_is_at_the_top_of_the_page(world: &mut WebWorld, name: String) {
    // The scroll is made once the months have been reloaded, so it is waited for rather than
    // read at once.
    let month = month_named(world, &name);
    let mut top = f64::NAN;
    for _ in 0..40 {
        top = maybe_box_of(&month).await.map_or(f64::NAN, |drawn| drawn.y);
        if top.abs() <= 1.0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("It is {top} pixels from the top.");
}

async fn width_of(found: &Locator) -> f64 {
    maybe_box_of(found).await.expect("It is not drawn.").width
}

#[then(regex = r#"^the column "(.*)" of the month "(.*)" is as wide as that of the month "(.*)"$"#)]
async fn the_column_of_the_month_is_as_wide_as_that_of_the_month(
    world: &mut WebWorld,
    column: String,
    one: String,
    other: String,
) {
    let heading = |name: &str| {
        having_text(
            &month_named(world, name).locator("thead th"),
            &format!("{column}$"),
        )
    };
    let first = width_of(&heading(&one)).await;
    let second = width_of(&heading(&other)).await;
    assert!(
        (first - second).abs() <= 1.0,
        "They are {first} and {second} pixels wide."
    );
}

#[then(regex = r#"^the month "(.*)" is as wide as the month "(.*)"$"#)]
async fn the_month_is_as_wide_as_the_month(world: &mut WebWorld, one: String, other: String) {
    let first = width_of(&month_named(world, &one)).await;
    let second = width_of(&month_named(world, &other)).await;
    assert!(
        (first - second).abs() <= 1.0,
        "They are {first} and {second} pixels wide."
    );
}

#[then(regex = r#"^the dates of the month "(.*)" fit their column$"#)]
async fn the_dates_of_the_month_fit_their_column(world: &mut WebWorld, name: String) {
    let cell = month_named(world, &name)
        .locator(".tournament-dates")
        .first();
    let (needed, given): (f64, f64) = cell
        .evaluate::<(f64, f64), ()>(
            "(element) => [element.scrollWidth, element.clientWidth]",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The dates could not be measured: {failure}"));
    assert!(needed <= given, "They need {needed} of {given}.");
}
