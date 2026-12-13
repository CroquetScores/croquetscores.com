//! The admin's offer to reload once the site has been deployed again (`newer_build.feature`). The
//! TypeScript is `specs/web/admin/newerBuild.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::WaitForOptions;
use serde_json::json;

use crate::support::control::{Method, call};
use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

// The build the admin was built to is no longer the one the site names.
#[given("the site is deployed again")]
async fn the_site_is_deployed_again(_world: &mut WebWorld) {
    let answer = call(Method::Post, "/build", Some(json!({}))).await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}

fn offer(world: &WebWorld) -> Locator {
    world.page().locator("[data-newer-build]")
}

/// Waits for the offer to reload, for as long as the TypeScript waits: fifteen seconds.
///
/// # Panics
///
/// Where no offer is made in that time.
async fn offered(world: &WebWorld) {
    offer(world)
        .wait_for(WaitForOptions::builder().timeout(15_000.0).build())
        .await
        .unwrap_or_else(|failure| panic!("The page does not offer to reload: {failure}"));
}

// The offer comes a moment after the answer that brings it, so it is waited for, and its absence
// is read once the page has settled on what it was shown.
#[then("the page offers to reload")]
async fn the_page_offers_to_reload(world: &mut WebWorld) {
    offered(world).await;
}

#[then("the page does not offer to reload")]
async fn the_page_does_not_offer_to_reload(world: &mut WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
    let count = offer(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The offer could not be counted: {failure}"));
    assert_eq!(count, 0, "The page offers to reload.");
}

#[then(expr = "the offer to reload says the words for {string}")]
async fn the_offer_to_reload_says_the_words_for(world: &mut WebWorld, key: String) {
    offered(world).await;
    let said = unmarked(
        &offer(world)
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The offer could not be read: {failure}")),
    );
    assert!(
        said.contains(words_for(&key)),
        "The offer says {said}, and not the words for {key}."
    );
}

#[given("the offer to reload is accepted")]
#[when("the offer to reload is accepted")]
async fn the_offer_to_reload_is_accepted(world: &mut WebWorld) {
    offer(world)
        .locator("button")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The offer could not be accepted: {failure}"));
}
