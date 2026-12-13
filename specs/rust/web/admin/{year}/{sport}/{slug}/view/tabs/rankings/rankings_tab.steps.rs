//! A tournament's Rankings tab (`rankings_tab.feature`). The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/view/tabs/rankings/rankings-tab.steps.ts`.
//!
//! Read from the tab's own panel, in the words English gives each key with the test locale's
//! marks taken off, so that a step says the same thing whatever language the page is in.
use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::attached;
use crate::public_rankings_the_file::request;
use crate::support::languages::unmarked;
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{Tab, open_tab, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

#[given(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
async fn the_rankings_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Rankings).await;
}

#[then(expr = "the tab does not say the words for {string}")]
async fn the_tab_does_not_say_the_words_for(world: &mut WebWorld, key: String) {
    let shown = unmarked(
        &tab_panel(world)
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}")),
    );
    assert!(!shown.contains(words_for(&key)), "The tab says {shown:?}.");
}

fn link_called(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world).get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(name).exact(true)),
    )
}

async fn links_called(world: &WebWorld, name: &str) -> usize {
    link_called(world, name)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"))
}

/// Where the link called `name` leads, read once it is on the page, as Playwright for TypeScript
/// waits for it before it reads.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting, or cannot be read.
async fn href_of(world: &WebWorld, name: &str) -> Option<String> {
    link_called(world, name)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link {name} could not be read: {failure}"))
}

#[then(expr = "the tab's link {string} is offered")]
async fn the_tabs_link_is_offered(world: &mut WebWorld, name: String) {
    let offered = links_called(world, &name).await;
    assert_eq!(offered, 1, "The tab offers {offered} links called {name}.");
}

#[then(expr = "the tab's link {string} is not offered")]
async fn the_tabs_link_is_not_offered(world: &mut WebWorld, name: String) {
    let offered = links_called(world, &name).await;
    assert_eq!(offered, 0, "The tab offers {offered} links called {name}.");
}

#[then(expr = "the tab's link {string} leads to {string}")]
async fn the_tabs_link_leads_to(world: &mut WebWorld, name: String, path: String) {
    let href = href_of(world, &name).await;
    assert_eq!(
        href.as_deref(),
        Some(path.as_str()),
        "The link {name} leads to {href:?}."
    );
}

#[then(expr = "the tab's link {string} is at least {int} pixels tall")]
async fn the_tabs_link_is_at_least_pixels_tall(world: &mut WebWorld, name: String, pixels: u32) {
    let link = link_called(world, &name);
    // Measured once it is on the page, since Playwright for Rust does not wait for it before it
    // measures, as Playwright for TypeScript does.
    attached(&link).await;
    let found = link
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The link {name} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("The link {name} is not laid out."));
    assert!(
        found.height >= f64::from(pixels),
        "It is {} pixels tall.",
        found.height
    );
}

// Followed as a request of its own, since a file is saved rather than shown, and the browser has
// no page to leave for it.
#[when(expr = "the tab's link {string} is followed")]
async fn the_tabs_link_is_followed(world: &mut WebWorld, name: String) {
    let href = href_of(world, &name)
        .await
        .unwrap_or_else(|| panic!("The link {name} leads nowhere."));
    request(world, &href).await;
}

#[then("every word in the tab is in the test locale")]
async fn every_word_in_the_tab_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "#tab-panel", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the tab came from elsewhere: {stray:?}"
    );
}
