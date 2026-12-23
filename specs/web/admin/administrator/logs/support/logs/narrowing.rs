//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: narrowing.

use std::time::Duration;

use cucumber::{then, when};
use playwright_rs::{Locator, WaitUntil};

use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::on_pages::pages::wait_for_address;
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::layout::show;

pub(super) fn severity(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing select[name=severity]")
}

pub(super) fn text(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing input[name=text]")
}

/// Checks again and again that the field `found` holds `expected`.
///
/// # Panics
///
/// Where it never does.
pub(super) async fn holds(found: &Locator, expected: &str) {
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.input_value(None).await)?;
        if read == expected {
            Ok(())
        } else {
            Err(format!("It holds {read:?}."))
        }
    })
    .await;
}

#[then(expr = "the severity is {string}")]
async fn the_severity_is(world: &mut WebWorld, chosen: String) {
    holds(&severity(world), &chosen).await;
}

#[when(expr = "the severity {string} is chosen")]
async fn the_severity_is_chosen(world: &mut WebWorld, chosen: String) {
    severity(world)
        .select_option(chosen.as_str(), None)
        .await
        .unwrap_or_else(|failure| panic!("The severity {chosen} could not be chosen: {failure}"));
}

#[when(expr = "{string} is entered to look up")]
async fn is_entered_to_look_up(world: &mut WebWorld, entered: String) {
    text(world)
        .fill(&entered, None)
        .await
        .unwrap_or_else(|failure| panic!("\"{entered}\" could not be entered: {failure}"));
}

// The form is sent to the server, so the page that answers is a new one; the steps after it wait
// for what they look at, which the old page cannot give.
#[when("the Show button is pressed")]
async fn the_show_button_is_pressed(world: &mut WebWorld) {
    show(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Show could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(Some(WaitUntil::Load))
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

/// The search of `url` as a feature writes it: a colon in it as itself, where a browser that sends
/// a form writes it `%3A`.
pub(super) fn search_of(url: &url::Url) -> String {
    url.query()
        .map_or_default(|query| format!("?{}", query.replace("%3A", ":")))
}

#[then(expr = "the address's search is {string}")]
async fn the_addresss_search_is(world: &mut WebWorld, search: String) {
    wait_for_address(world.page(), |url| search_of(url) == search).await;
}

// Given time to have moved, since a form that was sent would change the address only once the
// server had answered it.
#[then(expr = "the address's search is still {string}")]
async fn the_addresss_search_is_still(world: &mut WebWorld, search: String) {
    tokio::time::sleep(Duration::from_millis(500)).await;
    let url = url::Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(search_of(&url), search);
}

#[then(expr = "the text to look up is {string}")]
async fn the_text_to_look_up_is(world: &mut WebWorld, entered: String) {
    holds(&text(world), &entered).await;
}
