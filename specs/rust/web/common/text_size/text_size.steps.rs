//! The steps of `text_size.feature`: the size of a page's text, measured in the browser, and the
//! gestures of a reader's fingers that change it.
use cucumber::{given, then, when};
use serde_json::json;

use crate::support::browser::reopened_browser;
use crate::support::world::WebWorld;

// A browser's usual text is 16 pixels, which is what "its usual size" and every percentage below
// are measured against.
const USUAL_PIXELS: f64 = 16.0;

/// What the text measured at the moment a step wanted to compare against it: before a gesture, or
/// before the reader went somewhere else.
struct Remembered(f64);

/// What the text measured when the last gesture was done, which is the size a reader means by "as
/// it was" when they go somewhere else after making it.
struct AfterGesture(f64);

async fn text_pixels(world: &WebWorld) -> f64 {
    world
        .page()
        .evaluate::<(), f64>(
            "parseFloat(getComputedStyle(document.documentElement).fontSize)",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The text could not be measured: {failure}"))
}

fn remembering(world: &WebWorld) -> f64 {
    world
        .kept::<Remembered>()
        .map(|Remembered(pixels)| *pixels)
        .expect("No text size was noted to compare with.")
}

async fn remember(world: &mut WebWorld) {
    let pixels = text_pixels(world).await;
    world.keep(Remembered(pixels));
}

// Chromium is told to behave as a touch screen, and fingers are then put on the page through the
// protocol, so that what is tried is what a finger does to the browser rather than events written
// for the page to receive. Two fingers are put down either side of the middle of the page, moved
// to the distance wanted in steps, and lifted.
const MIDDLE_X: f64 = 200.0;
const MIDDLE_Y: f64 = 300.0;

/// A conversation with the browser's own protocol about the scenario's page, with touch switched
/// on.
async fn touch_session(world: &WebWorld) -> playwright_rs::protocol::CDPSession {
    let session = world
        .context()
        .new_cdp_session(world.page())
        .await
        .expect("a session of the browser's protocol");
    sent(
        &session,
        "Emulation.setTouchEmulationEnabled",
        json!({ "enabled": true, "maxTouchPoints": 2 }),
    )
    .await;
    session
}

async fn sent(
    session: &playwright_rs::protocol::CDPSession,
    method: &str,
    params: serde_json::Value,
) {
    session
        .send(method, Some(params))
        .await
        .unwrap_or_else(|failure| panic!("{method} was refused: {failure}"));
}

fn fingers(half_gap: f64) -> serde_json::Value {
    json!([
        { "x": MIDDLE_X - half_gap, "y": MIDDLE_Y, "id": 1 },
        { "x": MIDDLE_X + half_gap, "y": MIDDLE_Y, "id": 2 },
    ])
}

async fn pinch(world: &WebWorld, from_half_gap: f64, to_half_gap: f64) {
    let session = touch_session(world).await;
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchStart", "touchPoints": fingers(from_half_gap) }),
    )
    .await;
    let steps = 10;
    for step in 1..=steps {
        let half_gap =
            from_half_gap + (to_half_gap - from_half_gap) * f64::from(step) / f64::from(steps);
        sent(
            &session,
            "Input.dispatchTouchEvent",
            json!({ "type": "touchMove", "touchPoints": fingers(half_gap) }),
        )
        .await;
    }
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchEnd", "touchPoints": [] }),
    )
    .await;
    session.detach().await.expect("the session let go of");
}

async fn gesture(world: &mut WebWorld, from_half_gap: f64, to_half_gap: f64) {
    remember(world).await;
    pinch(world, from_half_gap, to_half_gap).await;
    let pixels = text_pixels(world).await;
    world.keep(AfterGesture(pixels));
}

// 40 pixels either side is a comfortable pair of fingers on a 400 pixel screen. A long way is far
// enough to be past either limit, however the page scales.
#[given("two fingers are pulled apart")]
#[when("two fingers are pulled apart")]
async fn two_fingers_are_pulled_apart(world: &mut WebWorld) {
    gesture(world, 40.0, 60.0).await;
}

#[given("two fingers are pinched together")]
#[when("two fingers are pinched together")]
async fn two_fingers_are_pinched_together(world: &mut WebWorld) {
    gesture(world, 60.0, 40.0).await;
}

#[when("two fingers are pulled apart a long way")]
async fn two_fingers_are_pulled_apart_a_long_way(world: &mut WebWorld) {
    gesture(world, 10.0, 190.0).await;
}

#[when("two fingers are pinched together a long way")]
async fn two_fingers_are_pinched_together_a_long_way(world: &mut WebWorld) {
    gesture(world, 190.0, 10.0).await;
}

#[when("one finger is dragged down the page")]
async fn one_finger_is_dragged_down_the_page(world: &mut WebWorld) {
    remember(world).await;
    let session = touch_session(world).await;
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchStart", "touchPoints": [{ "x": MIDDLE_X, "y": 200, "id": 1 }] }),
    )
    .await;
    for y in (220..=400).step_by(20) {
        sent(
            &session,
            "Input.dispatchTouchEvent",
            json!({ "type": "touchMove", "touchPoints": [{ "x": MIDDLE_X, "y": y, "id": 1 }] }),
        )
        .await;
    }
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchEnd", "touchPoints": [] }),
    )
    .await;
    session.detach().await.expect("the session let go of");
}

async fn open_help(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}/help", world.base_url), None)
        .await
        .expect("the help page opened");
}

#[given("the help page is open")]
async fn the_help_page_is_open(world: &mut WebWorld) {
    open_help(world).await;
}

#[when("the help page is opened")]
async fn the_help_page_is_opened(world: &mut WebWorld) {
    remember(world).await;
    open_help(world).await;
}

#[when("the browser is closed and opened again with what pages stored in it")]
async fn the_browser_is_closed_and_opened_again_with_what_pages_stored_in_it(world: &mut WebWorld) {
    remember(world).await;
    reopened_browser(world).await;
}

#[then("the text is larger than it was")]
async fn the_text_is_larger_than_it_was(world: &mut WebWorld) {
    let was = world
        .kept::<Remembered>()
        .map_or(USUAL_PIXELS, |Remembered(pixels)| *pixels);
    let now = text_pixels(world).await;
    assert!(
        now > was,
        "The text did not grow: it is {now} pixels, and was {was}."
    );
}

#[then("the text is smaller than it was")]
async fn the_text_is_smaller_than_it_was(world: &mut WebWorld) {
    let was = world
        .kept::<Remembered>()
        .map_or(USUAL_PIXELS, |Remembered(pixels)| *pixels);
    let now = text_pixels(world).await;
    assert!(
        now < was,
        "The text did not shrink: it is {now} pixels, and was {was}."
    );
}

// The sizes are compared exactly, as the TypeScript steps compare them: a size the page sets is a
// whole number of pixels, or a half, and is read back as it was set.
#[allow(clippy::float_cmp)]
#[then("the text is its usual size")]
async fn the_text_is_its_usual_size(world: &mut WebWorld) {
    assert_eq!(text_pixels(world).await, USUAL_PIXELS);
}

#[allow(clippy::float_cmp)]
#[then(expr = "the text is {int} percent of its usual size")]
async fn the_text_is_percent_of_its_usual_size(world: &mut WebWorld, percent: u32) {
    assert_eq!(
        text_pixels(world).await,
        USUAL_PIXELS * f64::from(percent) / 100.0
    );
}

#[allow(clippy::float_cmp)]
#[then("the text is as large as it was on the home page")]
async fn the_text_is_as_large_as_it_was_on_the_home_page(world: &mut WebWorld) {
    let pixels = world
        .kept::<AfterGesture>()
        .map(|AfterGesture(pixels)| *pixels)
        .expect("No text size was made on the home page.");
    assert_eq!(text_pixels(world).await, pixels);
}

#[allow(clippy::float_cmp)]
#[then("the text is as large as it was before the browser was closed")]
async fn the_text_is_as_large_as_it_was_before_the_browser_was_closed(world: &mut WebWorld) {
    assert_eq!(text_pixels(world).await, remembering(world));
}

// What the browser itself has done to the page, which is not the same as the text being larger:
// its own zoom would have shown here as a scale.
#[allow(clippy::float_cmp)]
#[then("the page is not zoomed")]
async fn the_page_is_not_zoomed(world: &mut WebWorld) {
    let scale = world
        .page()
        .evaluate::<(), f64>("window.visualViewport.scale", None)
        .await
        .expect("the page's scale");
    assert_eq!(scale, 1.0);
}

#[then("the page is no wider than the screen")]
async fn the_page_is_no_wider_than_the_screen(world: &mut WebWorld) {
    let (content, screen) = world
        .page()
        .evaluate::<(), (f64, f64)>(
            "[document.documentElement.scrollWidth, document.documentElement.clientWidth]",
            None,
        )
        .await
        .expect("the page's widths");
    assert!(
        content <= screen,
        "The page is {content} pixels in {screen}."
    );
}
