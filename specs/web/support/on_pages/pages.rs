//! What nearly every browser scenario says first: how big the window is and which page is open.
//! Here rather than beside one feature because most of them say it.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::protocol::{GetByRoleOptions, Viewport, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, Page};
use url::Url;

use super::super::asking::answers::open_and_keep_the_answer;
use super::super::browsing::browser::with_scripting;
use super::super::browsing::page_reads::said;
use super::super::locales::languages::unmarked;
use super::super::locales::marks::is_marked;
use super::super::running::control::{set_the_clock, setting_up_at};
use super::super::world::WebWorld;
use super::tournament_page::retried;

// As long as Playwright waits for an address before it gives up.
const ADDRESS_PATIENCE: Duration = Duration::from_secs(30);

/// Returns once the address of `page` satisfies `arrived`, which Playwright's `waitForURL` does
/// with a function: playwright-rs waits only for a pattern.
///
/// # Panics
///
/// Where the address never satisfies it, with the address the page is at.
pub async fn wait_for_address(page: &Page, arrived: impl Fn(&Url) -> bool) {
    let until = Instant::now() + ADDRESS_PATIENCE;
    loop {
        let at = page.url();
        if Url::parse(&at).is_ok_and(|url| arrived(&url)) {
            return;
        }
        assert!(
            Instant::now() <= until,
            "The page never came to the address waited for. It is at {at}."
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Opens the page at `path` on the site.
///
/// # Panics
///
/// Where the page will not open.
pub async fn opened(world: &WebWorld, path: &str) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

/// Returns once the page has loaded.
///
/// # Panics
///
/// Where it never loads.
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

async fn main_text(world: &WebWorld) -> String {
    world
        .page()
        .locator("main")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

#[given(expr = "a viewport {int} pixels wide")]
async fn a_viewport_pixels_wide(world: &mut WebWorld, width: u32) {
    // The height is not what these scenarios are about, so it is the same for all of them and
    // says nothing.
    world
        .page()
        .set_viewport_size(Viewport { width, height: 800 })
        .await
        .expect("the window made that wide");
}

#[given(regex = r"^a viewport (\d+) pixels wide and (\d+) pixels (?:tall|high)$")]
async fn a_viewport_pixels_wide_and_tall(world: &mut WebWorld, width: u32, height: u32) {
    world
        .page()
        .set_viewport_size(Viewport { width, height })
        .await
        .expect("the window made that size");
}

#[given("the home page is open")]
async fn the_home_page_is_open(world: &mut WebWorld) {
    opened(world, "/").await;
}

#[given("the home page is opened")]
#[when("the home page is opened")]
async fn the_home_page_is_opened(world: &mut WebWorld) {
    opened(world, "/").await;
}

#[given("scripting is switched on")]
async fn scripting_is_switched_on(world: &mut WebWorld) {
    with_scripting(world, None).await;
}

// Registering needs scripting, so a scenario that means to use the register page switches it on
// first; one that opens it without is sent away from it.
async fn open_register(world: &WebWorld) {
    opened(world, "/account/register").await;
}

async fn open_register_with_scripting(world: &mut WebWorld) {
    with_scripting(world, None).await;
    open_register(world).await;
}

#[given("the register page is open with scripting on")]
async fn the_register_page_is_open_with_scripting_on(world: &mut WebWorld) {
    open_register_with_scripting(world).await;
}

#[when("the register page is opened with scripting on")]
async fn the_register_page_is_opened_with_scripting_on(world: &mut WebWorld) {
    open_register_with_scripting(world).await;
}

#[given("the register page is open")]
async fn the_register_page_is_open(world: &mut WebWorld) {
    open_register(world).await;
}

#[when("the register page is opened")]
async fn the_register_page_is_opened(world: &mut WebWorld) {
    open_register(world).await;
}

// Asking for a way back in needs scripting as registering does.
async fn open_forgot_password_with_scripting(world: &mut WebWorld) {
    with_scripting(world, None).await;
    opened(world, "/account/forgot-password").await;
}

#[given("the forgot password page is open with scripting on")]
async fn the_forgot_password_page_is_open_with_scripting_on(world: &mut WebWorld) {
    open_forgot_password_with_scripting(world).await;
}

#[when("the forgot password page is opened with scripting on")]
async fn the_forgot_password_page_is_opened_with_scripting_on(world: &mut WebWorld) {
    open_forgot_password_with_scripting(world).await;
}

// The admin's front door. /admin itself only sends the reader here.
#[given("the admin is open")]
async fn the_admin_is_open(world: &mut WebWorld) {
    opened(world, "/admin/").await;
}

#[given("the admin is opened")]
#[when("the admin is opened")]
async fn the_admin_is_opened(world: &mut WebWorld) {
    opened(world, "/admin/").await;
}

#[given("a browser that runs scripts")]
async fn a_browser_that_runs_scripts(world: &mut WebWorld) {
    with_scripting(world, None).await;
}

// What time the site believes it is, which the scenario moves and nothing else does.
#[given(expr = "the server's clock reads {string}")]
async fn the_servers_clock_reads(_world: &mut WebWorld, moment: String) {
    set_the_clock(&moment).await;
    setting_up_at(&moment);
}

#[given(expr = "the page at {string} is opened")]
#[when(expr = "the page at {string} is opened")]
async fn the_page_at_is_opened(world: &mut WebWorld, path: String) {
    open_and_keep_the_answer(world, &path).await;
}

// Whether the page is the address it should be, which a page that goes on to change its own
// address, by what the reader chooses in it, has to be asked until it has. The choices after the
// question mark too where the address names any, since the page keeps what was chosen there.
#[then(expr = "the address is {string}")]
async fn the_address_is(world: &mut WebWorld, path: String) {
    wait_for_address(world.page(), |url| {
        let at = if path.contains('?') {
            match url.query() {
                Some(query) if !query.is_empty() => format!("{}?{query}", url.path()),
                _ => url.path().to_owned(),
            }
        } else {
            url.path().to_owned()
        };
        at == path
    })
    .await;
}

// What the page says, with the test locale's marks taken off so that it reads as its language
// does.
#[then(expr = "the page says {string}")]
async fn the_page_says(world: &mut WebWorld, words: String) {
    let shown = unmarked(&main_text(world).await);
    assert!(shown.contains(&words), "The page says {shown:?}.");
}

// In place of what was asked for, by the refusal's code: the words beside it are only its words.
// Asked again for a while, since the page says it once the site has answered.
#[then(expr = "the page is refused with {string}")]
async fn the_page_is_refused_with(world: &mut WebWorld, code: String) {
    let refused = world.page().locator("main .page-refused");
    refused
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page was not refused: {failure}"));
    assert_eq!(
        refused
            .get_attribute("data-refused")
            .await
            .expect("the refusal read"),
        Some(code)
    );
}

#[then(expr = "the page does not say {string}")]
async fn the_page_does_not_say(world: &mut WebWorld, words: String) {
    let shown = unmarked(&main_text(world).await);
    assert!(!shown.contains(&words), "The page says {shown:?}.");
}

// Said as a Given and as a When in the scenarios, each of which cucumber for Rust holds to its own
// keyword, so it is given both. A page opened with scripting off, which is how every browser
// scenario begins, and with it on, which a page that is read by scripts needs.
#[given(expr = "the page at {string} is opened with scripting off")]
#[when(expr = "the page at {string} is opened with scripting off")]
async fn the_page_at_is_opened_with_scripting_off(world: &mut WebWorld, path: String) {
    opened(world, &path).await;
}

#[when(expr = "the page at {string} is opened with scripting on")]
async fn the_page_at_is_opened_with_scripting_on(world: &mut WebWorld, path: String) {
    with_scripting(world, None).await;
    opened(world, &path).await;
}

#[then(expr = "the second-level heading is {string}")]
async fn the_second_level_heading_is(world: &mut WebWorld, heading: String) {
    let said = world
        .page()
        .locator("main h2")
        .first()
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(said.trim(), heading);
}

// Anywhere on the page, and not only where the name is drawn, so that this does not pass because
// the name was moved.
#[then("the header names no tournament")]
async fn the_header_names_no_tournament(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(".site-tournament")
            .count()
            .await
            .expect("the tournaments named counted"),
        0
    );
}

// A link in the page's content by its words, wherever it is.
#[then(expr = "{string} leads to {string}")]
async fn leads_to(world: &mut WebWorld, words: String, path: String) {
    let link = world.page().locator("main").get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(words.as_str()).exact(true)),
    );
    assert_eq!(
        link.count().await.expect("the links counted"),
        1,
        "There is no link {words}."
    );
    assert_eq!(
        link.get_attribute("href").await.expect("the link read"),
        Some(path)
    );
}

#[given(expr = "the page at {string} is open with scripting off")]
async fn the_page_at_is_open_with_scripting_off(world: &mut WebWorld, path: String) {
    opened(world, &path).await;
}

#[given("the menu button is pressed")]
#[when("the menu button is pressed")]
async fn the_menu_button_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("header details.menu > summary")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The menu button could not be pressed: {failure}"));
}

// The heading the page is headed by, which the admin draws once it has its answer.
#[then(expr = "the page's heading is {string}")]
async fn the_pages_heading_is(world: &mut WebWorld, heading: String) {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        let shown = world
            .page()
            .locator("main h1")
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
        let shown = shown.trim();
        if shown == heading {
            return;
        }
        if Instant::now() > until {
            assert_eq!(shown, heading);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

// The heading is in the words of the reader's language, which the test locale marks, so that it
// is not a word of the site's that no catalogue gave.
#[then("the page's heading is in the test locale")]
async fn the_pages_heading_is_in_the_test_locale(world: &mut WebWorld) {
    let heading = world.page().locator("main h1");
    retried(|| async {
        // Waited for a tenth of a second at a time, so that a heading not yet drawn is asked
        // about again rather than waited out.
        said(
            heading
                .wait_for(
                    WaitForOptions::builder()
                        .state(WaitForState::Attached)
                        .timeout(100.0)
                        .build(),
                )
                .await,
        )?;
        let shown = said(heading.inner_text().await)?;
        if is_marked(&shown) {
            Ok(())
        } else {
            Err(format!("The heading is {shown:?}."))
        }
    })
    .await;
}
