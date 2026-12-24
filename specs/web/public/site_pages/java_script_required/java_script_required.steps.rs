//! The page a reader without scripting is sent to from the register page and the forgot password
//! page, which says why.
use cucumber::{then, when};
use url::Url;

use crate::support::browsing::network::network_idle;
use crate::support::locales::languages::unmarked;
use crate::support::on_pages::pages::opened;
use crate::support::world::WebWorld;

const JAVA_SCRIPT_REQUIRED: &str = "/account/java-script-required";

#[when("the java script required page is opened")]
async fn the_java_script_required_page_is_opened(world: &mut WebWorld) {
    opened(world, JAVA_SCRIPT_REQUIRED).await;
}

// Arrived at, by whatever way: the refresh that sends a reader without scripting there happens
// once the page it is in has loaded, so this waits for the address to change rather than looking
// straight away.
#[then("the java script required page is shown")]
async fn the_java_script_required_page_is_shown(world: &mut WebWorld) {
    world
        .page()
        .wait_for_url(&format!("**{JAVA_SCRIPT_REQUIRED}*"), None)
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
    network_idle(world).await;
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), "/account/register");
}

#[then("the reader is told registering needs scripting switched on")]
async fn the_reader_is_told_registering_needs_scripting_switched_on(world: &mut WebWorld) {
    says(world, "Registering needs scripting switched on for this site, so that it can check that whoever is registering is a person. Switch it on, then register again.").await;
}

#[then("the reader is told asking for a way back in needs scripting switched on")]
async fn the_reader_is_told_asking_for_a_way_back_in_needs_scripting_switched_on(
    world: &mut WebWorld,
) {
    says(world, "Asking for a way back in needs scripting switched on for this site, so that it can check that whoever is asking is a person. Switch it on, then ask again.").await;
}

async fn says(world: &WebWorld, said: &str) {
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

#[then("the page offers a way to the forgot password page")]
async fn the_page_offers_a_way_to_the_forgot_password_page(world: &mut WebWorld) {
    offers_a_way_to(world, "/account/forgot-password").await;
}

#[then("the page offers no way to the register page")]
async fn the_page_offers_no_way_to_the_register_page(world: &mut WebWorld) {
    let links = world.page().locator(r#"main a[href="/account/register"]"#);
    let found = links.count().await.expect("the links counted");
    assert_eq!(found, 0, "The page offers a way to the register page.");
}

#[then("the page offers a way to the home page")]
async fn the_page_offers_a_way_to_the_home_page(world: &mut WebWorld) {
    offers_a_way_to(world, "/").await;
}
