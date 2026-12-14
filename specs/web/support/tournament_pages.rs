//! What a tournament's pages share as a scenario says it: how a competition's page is headed,
//! which section of the bar is the one being read, and which of its words are the site's and which
//! are the tournament's own. The TypeScript harness's was `specs/web/support/tournamentPages.ts`.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};

use super::marks::is_marked;
use super::ordinals::ordinal;
use super::tournament_page::retried;
use super::world::WebWorld;

// The sections the site's bar offers, found by their words.
fn section(label: &str) -> String {
    let quoted = serde_json::to_string(label).expect("the label written as a string");
    format!(".site-sections a:text-is({quoted})")
}

async fn bar_drawn(world: &WebWorld) {
    world
        .page()
        .locator(".site-sections")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The section bar was never drawn: {failure}"));
}

#[given(expr = "the section {string} is pressed")]
#[when(expr = "the section {string} is pressed")]
async fn the_section_is_pressed(world: &mut WebWorld, label: String) {
    bar_drawn(world).await;
    world
        .page()
        .locator(section(&label))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The section {label} would not be pressed: {failure}"));
}

#[when("the browser goes back")]
async fn the_browser_goes_back(world: &mut WebWorld) {
    world
        .page()
        .go_back(None)
        .await
        .unwrap_or_else(|failure| panic!("The browser would not go back: {failure}"));
}

#[then(expr = "the header names the tournament {string}")]
async fn the_header_names_the_tournament(world: &mut WebWorld, name: String) {
    let named = world
        .page()
        .locator("header.site-bar .site-tournament")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The header names no tournament: {failure}"));
    assert_eq!(named.trim(), name);
}

#[then(expr = "the section {string} leads to {string}")]
async fn the_section_leads_to(world: &mut WebWorld, label: String, path: String) {
    bar_drawn(world).await;
    let href = world
        .page()
        .locator(section(&label))
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The section {label} is not there: {failure}"));
    assert_eq!(href.as_deref(), Some(path.as_str()));
}

#[then(expr = "the page is headed {string}")]
async fn the_page_is_headed(world: &mut WebWorld, name: String) {
    let heading = world.page().locator("main h1").first();
    heading
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page has no heading: {failure}"));
    // A name kept from beside the heading is redrawn a moment after it is.
    retried(|| async {
        let found = heading
            .inner_text()
            .await
            .map_err(|failure| format!("The heading could not be read: {failure}"))?;
        if found.trim() == name {
            Ok(())
        } else {
            Err(format!(
                "The page is headed {:?}, not {name:?}.",
                found.trim()
            ))
        }
    })
    .await;
}

// The section bar, which is drawn again a moment after something on the page changes what it
// holds, so a claim about what it offers is given a few seconds to come true before it is called
// false. A claim that is true at once costs nothing.
const SECTIONS: &str = ".site-sections a";

async fn labels(world: &WebWorld) -> Vec<String> {
    bar_drawn(world).await;
    world
        .page()
        .locator(SECTIONS)
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The sections could not be read: {failure}"))
}

async fn settles(world: &WebWorld, holds: impl Fn(&[String]) -> bool) {
    let until = Instant::now() + Duration::from_secs(5);
    let mut found = labels(world).await;
    while !holds(&found) && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(100)).await;
        found = labels(world).await;
    }
    assert!(holds(&found), "The section bar offers {found:?}.");
}

#[then(expr = "the section {string} is offered")]
async fn the_section_is_offered(world: &mut WebWorld, label: String) {
    settles(world, |found| found.contains(&label)).await;
}

#[then(expr = "the section {string} is not offered")]
async fn the_section_is_not_offered(world: &mut WebWorld, label: String) {
    settles(world, |found| !found.contains(&label)).await;
}

#[then(regex = r"^(\d+) sections? (?:is|are) offered$")]
async fn sections_are_offered(world: &mut WebWorld, count: usize) {
    settles(world, |found| found.len() == count).await;
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth) section is "([^"]*)"$"#
)]
async fn the_nth_section_is(world: &mut WebWorld, which: String, label: String) {
    let at = ordinal(&which);
    settles(world, |found| found.get(at) == Some(&label)).await;
}

#[then("the first section is in the test locale")]
async fn the_first_section_is_in_the_test_locale(world: &mut WebWorld) {
    // Settled like the other steps about the bar: the sections can arrive after the bar does, and
    // a label read the moment the bar is there can be none yet.
    settles(world, |found| {
        found.first().is_some_and(|first| is_marked(first))
    })
    .await;
}

// The admin draws the section bar once it knows the competitions, so a step waits for it before
// looking: a bar looked at too soon is not yet there.
#[then("the page has a section bar")]
async fn the_page_has_a_section_bar(world: &mut WebWorld) {
    world
        .page()
        .locator("nav.site-sections")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page has no section bar: {failure}"));
}
