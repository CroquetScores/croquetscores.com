//! A reader who is signed in, and what the site makes of that, as a scenario about signing out
//! asks it: of the pages, which draw the way out of the account menu for a reader who is signed in
//! and the ways in for one who is not, and of the session the site holds, counted. A second
//! browser stands in for another device. The TypeScript harness's is
//! `specs/web/support/sessions.ts`.
use cucumber::then;
use playwright_rs::BrowserContext;
use playwright_rs::protocol::BrowserContextOptions;

use super::browser::the_browser;
use super::world::WebWorld;

// By what the menu offers: the way out is there for a reader who is signed in, and the ways in
// for one who is not. The person in the summary is drawn for everybody, so it says nothing about
// who is reading.
const SIGN_OUT_FORM: &str = r#"details.account-menu form[action="/account/sign-out"]"#;

// Asked of the page the reader is on, where it carries the account menu. The admin carries none,
// so a reader who has landed there is asked about on the home page instead, in another tab of the
// same browser, which leaves the page the scenario is on where it was.
async fn the_site_says_signed_in(world: &WebWorld) -> bool {
    let page = world.page();
    if count(&page.locator("details.account-menu")).await > 0 {
        return count(&page.locator(SIGN_OUT_FORM)).await > 0;
    }
    signed_in_on(world, world.context()).await
}

async fn count(found: &playwright_rs::Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be counted: {failure}"))
}

/// Whether the home page, opened in another tab of `context`, draws the way out for a reader who
/// is signed in.
///
/// # Panics
///
/// Where the tab will not open, or the home page will not open in it.
pub async fn signed_in_on(world: &WebWorld, context: &BrowserContext) -> bool {
    let home = context.new_page().await.expect("another tab");
    let opened = home.goto(&format!("{}/", world.base_url), None).await;
    let signed_in = match opened {
        Ok(_) => home
            .locator(SIGN_OUT_FORM)
            .count()
            .await
            .map(|found| found > 0),
        Err(failure) => Err(failure),
    };
    // Closed whatever was found, as the TypeScript harness closes it in a finally.
    let _ = home.close().await;
    signed_in.unwrap_or_else(|failure| panic!("The home page would not open: {failure}"))
}

#[then("the reader is signed out")]
async fn the_reader_is_signed_out(world: &mut WebWorld) {
    assert!(
        !the_site_says_signed_in(world).await,
        "The site says somebody is signed in."
    );
}

// What another device is to these scenarios: a browser of its own, with none of this one's
// cookies.
/// A browser of its own, standing in for another device, closed with the scenario.
///
/// # Panics
///
/// Where the browser will not open one.
pub async fn another_browser(world: &mut WebWorld) -> BrowserContext {
    let context = the_browser()
        .await
        .new_context_with_options(
            BrowserContextOptions::builder()
                .javascript_enabled(false)
                .extra_http_headers(world.extra_headers.clone())
                .build(),
        )
        .await
        .expect("a browser of another device's own");
    world.other_browsers.push(context.clone());
    context
}

#[then("the page is on the panel")]
async fn the_page_is_on_the_panel(world: &mut WebWorld) {
    assert_eq!(count(&world.page().locator(".panel")).await, 1);
}
