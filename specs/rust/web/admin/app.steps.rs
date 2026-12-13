//! Moving between the admin's pages (`app.feature`): whether the admin moved in place or had the
//! browser load the page again. The TypeScript is `specs/web/admin/App.steps.ts`.
//!
//! Whether the admin moved in place or had the browser load the page again is told by a value left
//! on the window: it survives anything the admin does, and nothing survives a page being loaded
//! afresh.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::protocol::{ClickOptions, KeyboardModifier, WaitForOptions, WaitForState};

use crate::support::menu_link::menu_link;
use crate::support::world::WebWorld;

/// Whether what the scenario left on the window is still there.
///
/// # Panics
///
/// Where the page cannot be asked.
async fn left(world: &WebWorld) -> bool {
    world
        .page()
        .evaluate::<(), bool>("() => globalThis.leftByTheScenario === true", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

#[given("something is left on the page")]
async fn something_is_left_on_the_page(world: &mut WebWorld) {
    world
        .page()
        .evaluate_expression("globalThis.leftByTheScenario = true")
        .await
        .unwrap_or_else(|failure| panic!("Nothing could be left on the page: {failure}"));
}

#[then("what was left on the page is still there")]
async fn what_was_left_on_the_page_is_still_there(world: &mut WebWorld) {
    assert!(left(world).await, "The page was loaded again.");
}

// Once the page that was headed for has loaded, so that the question is asked of it rather than
// of one on its way out.
#[then("what was left on the page is gone")]
async fn what_was_left_on_the_page_is_gone(world: &mut WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
    assert!(!left(world).await, "The page was not loaded again.");
}

// A page drawn in place is drawn a moment after the press, and until then the page it left is
// still showing its own heading, so the heading is waited on to become the one wanted rather than
// read once. Each read waits only a moment for a heading to be there, so that one not drawn yet
// reads as nothing and is asked about again rather than waited out.
#[given(expr = "the page comes to be headed {string}")]
#[then(expr = "the page comes to be headed {string}")]
async fn the_page_comes_to_be_headed(world: &mut WebWorld, name: String) {
    let heading = world.page().locator("main h1").first();
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let attached = heading
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(100.0)
                    .build(),
            )
            .await;
        let said = match attached {
            Ok(()) => heading.inner_text().await.unwrap_or_default(),
            Err(_) => String::new(),
        };
        let said = said.trim();
        if said == name {
            return;
        }
        assert!(Instant::now() < until, "The page is headed \"{said}\".");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

// In the header's navigation, which at this width is laid out rather than behind the menu button.
// The first that matches, as a click by a selector on the page takes.
#[when(expr = "the link {string} in the header is pressed")]
async fn the_link_in_the_header_is_pressed(world: &mut WebWorld, label: String) {
    world
        .page()
        .locator(menu_link(&label))
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The link {label} could not be pressed: {failure}"));
}

/// Whether the last press for a new tab was stopped, for the scenario it was in.
struct PressStopped(bool);

// Pressed as a reader asks for a new tab: with Control, or Command on a Mac. What the admin does
// with the press is told by whether anything it listens with stopped the browser following the
// link, read once every listener has had it, since the window hears a click last. Whether the
// browser then opens a tab is not waited on: a headless browser does not do it every time.
#[when(expr = "the section {string} is pressed to open it in a new tab")]
async fn the_section_is_pressed_to_open_it_in_a_new_tab(world: &mut WebWorld, label: String) {
    let page = world.page();
    page.evaluate_expression(
        r#"(() => {
          window.addEventListener("click", (event) => {
            window.pressStopped = event.defaultPrevented;
          }, { once: true });
        })()"#,
    )
    .await
    .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    page.locator(format!(r#"nav.site-sections a:text-is("{label}")"#))
        .first()
        .click(Some(
            ClickOptions::builder()
                .modifiers(vec![KeyboardModifier::ControlOrMeta])
                .build(),
        ))
        .await
        .unwrap_or_else(|failure| panic!("The section {label} could not be pressed: {failure}"));
    let stopped = page
        .evaluate::<(), Option<bool>>("() => window.pressStopped", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    let stopped = stopped.expect("The press was not heard.");
    world.keep(PressStopped(stopped));
}

#[then("the press is left to the browser")]
async fn the_press_is_left_to_the_browser(world: &mut WebWorld) {
    let PressStopped(stopped) = world
        .kept::<PressStopped>()
        .expect("Nothing was pressed for a new tab.");
    assert!(!stopped, "The admin stopped the browser following it.");
}
