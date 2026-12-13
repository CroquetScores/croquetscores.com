//! The steps of `visited_tournaments.feature`: the tournaments a device has visited, which the home
//! page lists above the others, and the cookie that remembers them. The lists themselves are
//! `support/tournament_lists.rs`'s.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{Cookie, FilterOptions};

use crate::common_remembered_sorting_remembered_sorting::decoded;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::ordinals::ordinal;
use crate::support::tournament_lists::{box_of, list, rows};
use crate::support::world::WebWorld;

fn visited(world: &WebWorld) -> Locator {
    list(world, "visited tournaments")
}

/// A tournament's name in a list, found by the whole of its text, as the TypeScript step finds it
/// with a regular expression anchored at both ends.
fn named_exactly(name: &str) -> String {
    format!(
        ".tournament-name >> internal:has-text={}",
        pattern_in_selector(&format!("^{name}$"))
    )
}

async fn count(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be counted: {failure}"))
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
    let row = rows(world, "visited tournaments")
        .nth(i32::try_from(ordinal(&which)).expect("a place on the page"));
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
