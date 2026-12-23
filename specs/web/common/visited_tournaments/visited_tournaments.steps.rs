//! The steps of `visited_tournaments.feature`: the tournaments a device has visited, which the home
//! page lists above the others, and the cookie that remembers them. The lists themselves are
//! `support/on_pages/tournament_lists.rs`'s.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{ClickOptions, Cookie, FilterOptions, FulfillOptions, Position};

use crate::common_remembered_sorting_remembered_sorting::decoded;
use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::page_reads::{attribute_of, count_of, nth};
use crate::support::on_pages::modal_dialog::pattern_in_selector;
use crate::support::on_pages::pages::loaded;
use crate::support::on_pages::tournament_lists::{box_of, list, rows};
use crate::support::world::WebWorld;

fn visited(world: &WebWorld) -> Locator {
    list(world, "visited tournaments")
}

/// A tournament's name in a list, found by the whole of its text.
fn named_exactly(name: &str) -> String {
    format!(
        ".tournament-name >> internal:has-text={}",
        pattern_in_selector(&format!("^{name}$"))
    )
}

async fn count(found: &Locator) -> usize {
    count_of(found, "The page could not be counted").await
}

#[then(expr = "the content has the text {string}")]
async fn the_content_has_the_text(world: &mut WebWorld, text: String) {
    let found = count(&world.page().locator(format!(r#"text="{text}""#))).await;
    assert!(found > 0, r#"The text "{text}" was not found on the page"#);
}

#[then("the home page has no list of visited tournaments")]
async fn the_home_page_has_no_list_of_visited_tournaments(world: &mut WebWorld) {
    assert_eq!(count(&visited(world)).await, 0);
}

#[then(regex = r"^(\d+) visited tournaments? (?:is|are) listed$")]
async fn visited_tournaments_are_listed(world: &mut WebWorld, expected: usize) {
    assert_eq!(count(&rows(world, "visited tournaments")).await, expected);
}

#[then(regex = r#"^the (first|second|third|fourth|fifth) of the visited tournaments is "(.*)"$"#)]
async fn the_nth_of_the_visited_tournaments_is(world: &mut WebWorld, which: String, name: String) {
    let row = nth(&rows(world, "visited tournaments"), ordinal(&which));
    let said = row
        .locator(".tournament-name")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The {which} could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(said.trim(), name);
}

#[then(expr = "{string} is not among the visited tournaments")]
async fn is_not_among_the_visited_tournaments(world: &mut WebWorld, name: String) {
    let named = rows(world, "visited tournaments")
        .filter(FilterOptions::default().has(world.page().locator(named_exactly(&name))));
    assert_eq!(count(&named).await, 0);
}

#[when(regex = r#"^the name of "(.*)" in the visited tournaments is pressed$"#)]
async fn the_name_in_the_visited_tournaments_is_pressed(world: &mut WebWorld, name: String) {
    visited(world)
        .locator(named_exactly(&name))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page loaded");
}

// Where each is on the page, which is what a reader sees of the order.
#[then("the visited tournaments are above the filter")]
async fn the_visited_tournaments_are_above_the_filter(world: &mut WebWorld) {
    let filter = box_of(&world.page().locator("form.tournament-filter")).await;
    let shown = box_of(&visited(world)).await;
    assert!(
        filter.y >= shown.y + shown.height,
        "The filter starts {} pixels down.",
        filter.y
    );
}

#[then("the visited tournaments are above the recent results")]
async fn the_visited_tournaments_are_above_the_recent_results(world: &mut WebWorld) {
    let recent = box_of(&list(world, "recent results")).await;
    let shown = box_of(&visited(world)).await;
    assert!(
        recent.y >= shown.y + shown.height,
        "The recent results start {} pixels down.",
        recent.y
    );
}

// The cookie is read from the browser, which is where the reader has it, rather than from what the
// server sent: it is what comes back that matters.
#[then(expr = "the cookie that remembers the visited tournaments does not name {string}")]
async fn the_cookie_that_remembers_the_visited_tournaments_does_not_name(
    world: &mut WebWorld,
    address: String,
) {
    let cookies = world
        .context()
        .cookies(None)
        .await
        .expect("the browser's cookies");
    let kept = cookies
        .iter()
        .find(|cookie| cookie.name == "visited")
        .expect("No cookie remembers the visited tournaments.");
    assert!(
        !decoded(&kept.value).contains(&address),
        "The cookie names the reader."
    );
}

#[given(expr = "the cookie that remembers the visited tournaments is set to {string}")]
async fn the_cookie_that_remembers_the_visited_tournaments_is_set_to(
    world: &mut WebWorld,
    value: String,
) {
    let host = url::Url::parse(&world.base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .expect("the site's address");
    let mut cookie = Cookie::new("visited", value).domain(host);
    cookie.secure = true;
    world
        .context()
        .add_cookies(&[cookie])
        .await
        .expect("the cookie set");
}

// Removing one ----------------------------------------------------------------------------------

// The button in the row of the tournament named `name`, found by the row and not by what the
// button is called, so that a step that asks what it is called is not answered by having found it.
fn remove_button(world: &WebWorld, name: &str) -> Locator {
    rows(world, "visited tournaments")
        .filter(FilterOptions::default().has(world.page().locator(named_exactly(name))))
        .locator(".tournament-remove button")
}

#[given(expr = "{string} is removed from the visited tournaments")]
#[when(expr = "{string} is removed from the visited tournaments")]
async fn is_removed_from_the_visited_tournaments(world: &mut WebWorld, name: String) {
    remove_button(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be removed: {failure}"));
    loaded(world).await;
}

// A press that just misses the cross, where a long name that wraps has made the row, and so the
// button's cell, taller than the button. The point is found from where the two are drawn, and the
// step fails where the cell has no room beside the button, rather than pressing the button and
// passing for the wrong reason.
#[when(expr = "the cell of the button that removes {string} is pressed beside the button")]
async fn the_cell_of_the_button_is_pressed_beside_the_button(world: &mut WebWorld, name: String) {
    let button = remove_button(world, &name);
    let cell = rows(world, "visited tournaments")
        .filter(FilterOptions::default().has(world.page().locator(named_exactly(&name))))
        .locator(".tournament-remove");
    let (cell_box, button_box) = (box_of(&cell).await, box_of(&button).await);
    let above = button_box.y - cell_box.y;
    let below = (cell_box.y + cell_box.height) - (button_box.y + button_box.height);
    let y = if above >= below {
        above / 2.0
    } else {
        cell_box.height - below / 2.0
    };
    assert!(
        above.max(below) >= 4.0,
        "The cell of the button that removes {name} has no room beside the button to press."
    );
    cell.click(Some(
        ClickOptions::builder()
            .position(Position {
                x: cell_box.width / 2.0,
                y,
            })
            .build(),
    ))
    .await
    .unwrap_or_else(|failure| {
        panic!("The cell beside {name}'s button could not be pressed: {failure}")
    });
    loaded(world).await;
}

#[then(expr = "the button that removes {string} from the visited tournaments is named {string}")]
async fn the_button_that_removes_is_named(world: &mut WebWorld, name: String, named: String) {
    assert_eq!(
        attribute_of(&remove_button(world, &name), "aria-label").await,
        Some(named)
    );
}

#[then(
    regex = r#"^the button that removes "(.*)" from the visited tournaments is at least (\d+) pixels (tall|wide)$"#
)]
async fn the_button_that_removes_is_at_least(
    world: &mut WebWorld,
    name: String,
    pixels: u32,
    which: String,
) {
    let drawn = box_of(&remove_button(world, &name)).await;
    let measured = if which == "tall" {
        drawn.height
    } else {
        drawn.width
    };
    assert!(
        measured >= f64::from(pixels),
        "The button that removes {name} is {} pixels {which}, and wanted {pixels}.",
        measured.round()
    );
}

// Read from the browser, as the cookie's other steps are: a cookie the server sent to be forgotten
// is one the browser no longer has.
#[then("no cookie remembers the visited tournaments")]
async fn no_cookie_remembers_the_visited_tournaments(world: &mut WebWorld) {
    let cookies = world
        .context()
        .cookies(None)
        .await
        .expect("the browser's cookies");
    assert!(
        cookies.iter().all(|cookie| cookie.name != "visited"),
        "A cookie still remembers the visited tournaments."
    );
}

/// Served into the browser by the scenario rather than by a second server, as the theme's is: the
/// address is made up, and the browser treats it as the separate site it names.
const ELSEWHERE: &str = "http://elsewhere.example/";

#[given(expr = "a page on another site with a button that removes {string} here")]
async fn a_page_on_another_site_with_a_button_that_removes_here(
    world: &mut WebWorld,
    address: String,
) {
    let target = format!("{}/", world.base_url);
    let body = format!(
        r#"<!doctype html>
<title>Something else entirely</title>
<form method="post" action="{target}">
  <input type="hidden" name="remove" value="{address}" />
  <button type="submit">Claim your prize</button>
</form>"#
    );
    world
        .page()
        .route(ELSEWHERE, move |route| {
            let body = body.clone();
            async move {
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .content_type("text/html")
                            .body_string(body)
                            .build(),
                    )
                    .await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
    world.elsewhere = Some(ELSEWHERE.to_owned());
}
