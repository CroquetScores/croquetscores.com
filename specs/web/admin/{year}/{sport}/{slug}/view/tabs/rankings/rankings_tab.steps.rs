//! A tournament's Rankings tab (`rankings_tab.feature`).
//!
//! Read from the tab's own panel, in the words English gives each key with the test locale's
//! marks taken off, so that a step says the same thing whatever language the page is in. The
//! competitions the file leaves out are read from the list beneath the links, by row, each row's
//! name and the reason beneath it.
use cucumber::{given, then, when};
use playwright_rs::{AriaRole, Locator};

use crate::public_rankings_the_file::request;
use crate::support::languages::unmarked;
use crate::support::marks::unmarked_within;
use crate::support::matching::exact_role;
use crate::support::page_reads::{attached, read};
use crate::support::tournament_page::{Tab, eventually, open_tab, settled, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

#[given(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
async fn the_rankings_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Rankings).await;
}

#[then(expr = "the tab does not say the words for {string}")]
async fn the_tab_does_not_say_the_words_for(world: &mut WebWorld, key: String) {
    let shown = said_in_the_tab(world).await;
    assert!(!shown.contains(words_for(&key)), "The tab says {shown:?}.");
}

fn link_called(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world).get_by_role(AriaRole::Link, Some(exact_role(name)))
}

async fn links_called(world: &WebWorld, name: &str) -> usize {
    link_called(world, name)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"))
}

/// Where the link called `name` leads, read once it is on the page, as Playwright for JavaScript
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
    // measures, as Playwright for JavaScript does.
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

/// What the tab says once it has the competitions the file leaves out, with the test locale's marks
/// taken off.
///
/// # Panics
///
/// Where the tab never settles or cannot be read.
async fn said_in_the_tab(world: &WebWorld) -> String {
    settled(world).await;
    unmarked(
        &tab_panel(world)
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}")),
    )
}

// The tab is busy until it has asked which competitions the file leaves out, so it is whole once
// it has settled, and a step saying it does not say something need not wait any longer.
#[then(expr = "the tab says {string}")]
async fn the_tab_says(world: &mut WebWorld, words: String) {
    let shown = said_in_the_tab(world).await;
    assert!(shown.contains(&words), "The tab says {shown:?}.");
}

#[then(expr = "the tab does not say {string}")]
async fn the_tab_does_not_say(world: &mut WebWorld, words: String) {
    let shown = said_in_the_tab(world).await;
    assert!(!shown.contains(&words), "The tab says {shown:?}.");
}

/// The rows of the list of competitions the file leaves out, each as its name and the reason
/// beneath it, in the order the tab lists them; none where it lists none.
async fn not_included(world: &WebWorld) -> Result<Vec<(String, String)>, String> {
    let rows = tab_panel(world).locator("ul.listed > .listed-item");
    let count = read(rows.count().await, "The list could not be read")?;
    let mut listed = Vec::with_capacity(count);
    for at in 0..count {
        let row = rows.nth(i32::try_from(at).map_err(|failure| failure.to_string())?);
        let name = read(
            row.locator(".listed-name").inner_text().await,
            "A name could not be read",
        )?;
        let why = read(
            row.locator(".listed-about").inner_text().await,
            "A reason could not be read",
        )?;
        listed.push((
            unmarked(&name).trim().to_owned(),
            unmarked(&why).trim().to_owned(),
        ));
    }
    Ok(listed)
}

async fn names_not_included(world: &WebWorld) -> Vec<String> {
    not_included(world)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

// Waited for, since a tab chosen again may still be showing the one before it for a moment.
#[then(expr = "{string} is listed as not included")]
async fn is_listed_as_not_included(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = not_included(world).await?;
        if listed.iter().any(|(listed_name, _)| *listed_name == name) {
            Ok(())
        } else {
            Err(format!("The tab lists as not included {listed:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is not listed as not included")]
async fn is_not_listed_as_not_included(world: &mut WebWorld, name: String) {
    settled(world).await;
    let names = names_not_included(world).await;
    assert!(
        !names.contains(&name),
        "The tab lists as not included {names:?}."
    );
}

#[then(regex = r#"^the (first|second) competition listed as not included is "([^"]*)"$"#)]
async fn the_competition_listed_as_not_included_is(
    world: &mut WebWorld,
    place: String,
    name: String,
) {
    let at = usize::from(place == "second");
    settled(world).await;
    let names = names_not_included(world).await;
    assert_eq!(
        names.get(at),
        Some(&name),
        "The tab lists as not included {names:?}."
    );
}

// The reason is said in brackets after the name, which are the language's to write, so a step
// names the reason without them.
#[then(expr = "the reason given for {string} is {string}")]
async fn the_reason_given_for_is(world: &mut WebWorld, name: String, why: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = not_included(world).await?;
        let given = listed
            .iter()
            .find(|(listed_name, _)| *listed_name == name)
            .map(|(_, given)| given.trim_start_matches('(').trim_end_matches(')'));
        if given == Some(why.as_str()) {
            Ok(())
        } else {
            Err(format!("The tab lists as not included {listed:?}."))
        }
    })
    .await;
}
