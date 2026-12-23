//! The steps of `home_screen_link.feature`: the footer's link to the help about adding the site to
//! a home screen, as the browser shows it.
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::support::locales::languages::{CLOSES, OPENS};
use crate::support::world::WebWorld;

/// A link of the footer's row of links, by the words it is called.
fn link_called(world: &WebWorld, words: &str) -> Locator {
    world
        .page()
        .locator("footer.site-footer .site-footer-links a")
        .filter(FilterOptions::default().has_text(words))
}

#[then(expr = "the footer link {string} leads to {string}")]
async fn the_footer_link_leads_to(world: &mut WebWorld, words: String, address: String) {
    let href = link_called(world, &words)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be read: {failure}"));
    assert_eq!(href, Some(address));
}

#[then(expr = "the footer link {string} is in the test locale")]
async fn the_footer_link_is_in_the_test_locale(world: &mut WebWorld, words: String) {
    let shown = link_called(world, &words)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be read: {failure}"));
    let shown = shown.trim();
    assert!(
        shown.starts_with(OPENS) && shown.ends_with(CLOSES),
        "{shown}"
    );
}

#[when(expr = "the footer link {string} is followed")]
async fn the_footer_link_is_followed(world: &mut WebWorld, words: String) {
    link_called(world, &words)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be followed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page it leads to loaded");
}

#[then(expr = "the footer link {string} is at least {int} pixels tall")]
async fn the_footer_link_is_at_least_pixels_tall(world: &mut WebWorld, words: String, pixels: u32) {
    let found = link_called(world, &words)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be measured: {failure}"));
    let found = found.unwrap_or_else(|| panic!("{words} is not on the page."));
    assert!(
        found.height >= f64::from(pixels),
        "It is {} pixels tall.",
        found.height
    );
}
