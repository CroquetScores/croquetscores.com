//! The steps of `commentary.feature`, in `public/tournaments/commentary/commentary.steps.rs`: the
//! window, and time.

use crate::support::browsing::browser::with_scripting;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::Request;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;
use url::Url;

#[given("the page is scrolled to its top")]
async fn the_page_is_scrolled_to_its_top(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<serde_json::Value>("globalThis.scrollTo(0, 0)", ())
        .await
        .expect("the page scrolled");
}

/// How tall the browser's window is.
///
/// # Panics
///
/// Where the browser has no window size.
fn window_height(world: &WebWorld) -> f64 {
    f64::from(
        world
            .page()
            .viewport_size()
            .expect("The browser has no window size.")
            .height,
    )
}

// Its foot on the window's, to the pixel a browser rounds to.
#[then("the Add comment button is at the bottom of the window")]
async fn the_add_comment_button_is_at_the_bottom_of_the_window(world: &mut WebWorld) {
    let button = world
        .page()
        .locator("main .comment-form-add button")
        .bounding_box()
        .await
        .expect("the button measured")
        .expect("The Add comment button is not drawn.");
    let foot = button.y + button.height;
    let window = window_height(world);
    assert!(
        (foot - window).abs() <= 1.0,
        "The button's foot is at {foot}, and the window's at {window}."
    );
}

#[given("the browser has scripting on")]
async fn the_browser_has_scripting_on(world: &mut WebWorld) {
    with_scripting(world, None).await;
}

// The browser's clock moves only when the scenario says time passes, so that a quarter of a
// minute is a quarter of a minute without waiting one.
#[given("the browser's clock is held by the scenario")]
async fn the_browsers_clock_is_held_by_the_scenario(world: &mut WebWorld) {
    world
        .page()
        .clock()
        .expect("the browser's clock")
        .install(None)
        .await
        .expect("the browser's clock held");
}

// Moved on as Playwright's `fastForward` moves it, which fires each timer due in the time at most
// once: Playwright for Rust has no `runFor`, which would fire a repeating one as often as it fell
// due. The page asks for the comments every quarter of a minute, so no time a scenario passes has
// it due more than once.
async fn clock_moved_on(world: &WebWorld, milliseconds: u64) {
    world
        .page()
        .clock()
        .expect("the browser's clock")
        .fast_forward(milliseconds)
        .await
        .expect("the browser's clock moved on");
}

// Long enough for the page to ask for the comments again, and waited on until it has been
// answered.
#[given("a quarter of a minute passes")]
#[when("a quarter of a minute passes")]
async fn a_quarter_of_a_minute_passes(world: &mut WebWorld) {
    let (tell, told) = oneshot::channel::<()>();
    let tell = Arc::new(Mutex::new(Some(tell)));
    world
        .page()
        .on_request_finished(move |request: Request| {
            let tell = tell.clone();
            async move {
                let path = Url::parse(&request.url()).map_or_default(|url| url.path().to_owned());
                if request.method() == "GET"
                    && path.ends_with("/comments")
                    && let Some(tell) = tell.lock().expect("who to tell").take()
                {
                    let _ = tell.send(());
                }
                Ok(())
            }
        })
        .await
        .expect("the page watched");
    clock_moved_on(world, 15_000).await;
    tokio::time::timeout(Duration::from_secs(30), told)
        .await
        .expect("The page never asked for the comments again.")
        .expect("the page watched");
}

#[given(expr = "{int} seconds pass on the browser's clock")]
#[when(expr = "{int} seconds pass on the browser's clock")]
async fn seconds_pass_on_the_browsers_clock(world: &mut WebWorld, seconds: u64) {
    clock_moved_on(world, seconds * 1000).await;
}
