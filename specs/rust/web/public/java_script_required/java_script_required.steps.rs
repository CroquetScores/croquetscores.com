//! The page a reader without scripting is sent to from the register page, which says why. The
//! TypeScript steps are `specs/web/public/java-script-required/javaScriptRequired.steps.ts`.
use cucumber::{then, when};
use playwright_rs::WaitUntil;
use url::Url;

use crate::support::languages::unmarked;
use crate::support::world::WebWorld;

const JAVA_SCRIPT_REQUIRED: &str = "/account/java-script-required";

#[when("the java script required page is opened")]
async fn the_java_script_required_page_is_opened(world: &mut WebWorld) {
    world
        .page()
        .goto(&format!("{}{JAVA_SCRIPT_REQUIRED}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{JAVA_SCRIPT_REQUIRED} would not open: {failure}"));
}

// Arrived at, by whatever way: the refresh that sends a reader without scripting there happens
// once the page it is in has loaded, so this waits for the address to change rather than looking
// straight away.
#[then("the java script required page is shown")]
async fn the_java_script_required_page_is_shown(world: &mut WebWorld) {
    world
        .page()
        .wait_for_url(&format!("**{JAVA_SCRIPT_REQUIRED}"), None)
        .await
        .unwrap_or_else(|failure| {
            panic!(
                "The page never came to {JAVA_SCRIPT_REQUIRED}: it is at {}. {failure}",
                world.page().url()
            )
        });
}

// Still there once the page has settled: a refresh that was going to happen would have happened
// by then.
#[then("the register page is shown")]
async fn the_register_page_is_shown(world: &mut WebWorld) {
    world
        .page()
        .wait_for_load_state(Some(WaitUntil::NetworkIdle))
        .await
        .unwrap_or_else(|failure| panic!("The page never settled: {failure}"));
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), "/account/register");
}

#[then("the reader is told registering needs scripting switched on")]
async fn the_reader_is_told_registering_needs_scripting_switched_on(world: &mut WebWorld) {
    let said = "Registering needs scripting switched on for this site, so that it can check that whoever is registering is a person. Switch it on, then register again.";
    let content = world
        .page()
        .locator("main")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        unmarked(&content).contains(said),
        "The page does not say why."
    );
}

async fn offers_a_way_to(world: &WebWorld, path: &str) {
    let links = world.page().locator(format!(r#"main a[href="{path}"]"#));
    let found = links.count().await.expect("the links counted");
    assert!(found > 0, "The page offers no way to {path}.");
}

#[then("the page offers a way to the register page")]
async fn the_page_offers_a_way_to_the_register_page(world: &mut WebWorld) {
    offers_a_way_to(world, "/account/register").await;
}

#[then("the page offers a way to the home page")]
async fn the_page_offers_a_way_to_the_home_page(world: &mut WebWorld) {
    offers_a_way_to(world, "/").await;
}
