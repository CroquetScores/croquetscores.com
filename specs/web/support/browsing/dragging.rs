//! A row of one of a tab's lists dragged into another place by its handle, with a mouse or a
//! finger, and what the handle is like: shared by the tabs whose rows can be dragged
//! (`useDragToPlace.ts`), a competition's players, a tournament's players and its competitions,
//! so that each is dragged the same way and held to the same things. Each tab's steps say which
//! row they mean; these do the dragging.
use cucumber::when;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use playwright_rs::protocol::{CDPSession, MouseOptions};
use serde_json::{Value, json};

use super::super::locales::marks::is_marked;
use super::super::on_pages::tournament_page::{eventually, settled, tab_panel};
use super::super::world::WebWorld;
use super::matching::exactly;
use super::ordinals::ordinal;
use super::page_reads::{attached_within, nth, read};

/// What a row is dragged by.
pub fn handle_in(row: &Locator) -> Locator {
    row.locator(".listed-handle")
}

/// The row at `place` among every row the tab lists, the first list first: those playing or in
/// use, then the withdrawn or archived.
pub fn row_listed(world: &WebWorld, place: &str) -> Locator {
    nth(
        &tab_panel(world).locator("ul[data-listed] > .listed-item"),
        ordinal(place),
    )
}

/// The rows of the tab's list called `list`, as its `data-listed` names it.
pub fn rows_of(world: &WebWorld, list: &str) -> Locator {
    tab_panel(world).locator(format!(r#"ul[data-listed="{list}"] > .listed-item"#))
}

/// The middle of `found` in the window, once it is drawn.
async fn middle_of(found: &Locator, what: &str) -> (f64, f64) {
    attached_within(found, 5_000.0)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not there: {failure}"));
    let found = found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not laid out."));
    (found.x + found.width / 2.0, found.y + found.height / 2.0)
}

/// Where a drag of `row` onto `onto` begins and ends: on the row's handle, and as far down or up
/// as the middle of `onto` is from the middle of the row, so that the row's middle comes to rest
/// on the other's, which is letting it go there. The page is scrolled first so that the way the
/// pointer goes is in the middle of the window below the pinned bar, since a pointer is only ever
/// in the window, and one held near its edge scrolls the page: two rows can be further apart than
/// the window is tall, as on a narrow screen, where the pointer's way is not. Below the bar,
/// because a handle under it is pressed on the bar and not on the row: where the site's name
/// wraps, the bar is a line taller, and the middle of the whole window left the first row's handle
/// under it.
pub async fn drag_path(world: &WebWorld, row: &Locator, onto: &Locator) -> ((f64, f64), f64) {
    settled(world).await;
    let (_, pressed) = middle_of(&handle_in(row), "The handle").await;
    let (_, from) = middle_of(row, "The row dragged").await;
    let (_, to) = middle_of(onto, "The row let go on").await;
    let middle = f64::midpoint(pressed, pressed + to - from);
    world
        .page()
        .evaluate_expression(&format!(
            "window.scrollBy(0, {middle} - (document.querySelector('header.site-bar').getBoundingClientRect().bottom + window.innerHeight) / 2)"
        ))
        .await
        .unwrap_or_else(|failure| panic!("The page could not be scrolled: {failure}"));
    let (x, y) = middle_of(&handle_in(row), "The handle").await;
    let (_, from) = middle_of(row, "The row dragged").await;
    let (_, to) = middle_of(onto, "The row let go on").await;
    ((x, y), y + to - from)
}

// Moved in several steps, so that the page is told of the pointer on its way, as a hand moves
// it, and first by a little, as a hand lifts a row before taking it anywhere.
const STEPS: u32 = 10;

/// Presses the mouse at `(x, y)` and holds it at `to` down the window, without letting go.
pub async fn mouse_held(world: &WebWorld, (x, y): (f64, f64), to: f64) {
    let mouse = world.page().mouse();
    let moving = |steps| MouseOptions::builder().steps(steps).build();
    mouse
        .move_to(x, y, None)
        .await
        .unwrap_or_else(|failure| panic!("The pointer could not be moved: {failure}"));
    mouse
        .down(None)
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be pressed: {failure}"));
    mouse
        .move_to(x, y + if to < y { -8.0 } else { 8.0 }, moving(2))
        .await
        .unwrap_or_else(|failure| panic!("The row could not be lifted: {failure}"));
    mouse
        .move_to(x, to, moving(STEPS))
        .await
        .unwrap_or_else(|failure| panic!("The row could not be dragged: {failure}"));
}

/// Lets go of the mouse wherever it is.
pub async fn mouse_let_go(world: &WebWorld) {
    world
        .page()
        .mouse()
        .up(None)
        .await
        .unwrap_or_else(|failure| panic!("The row could not be let go: {failure}"));
}

/// The row of the tab's lists whose name is `name`, exactly: "Ann" is in "Ann Archer".
fn row_named(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(name))),
            ),
        )
}

// A competition's players set apart are withdrawn and a tournament's archived; a player let go
// among them goes last of those in use on either tab.
#[when(regex = r#"^the player "([^"]*)" is dragged onto the (withdrawn|archived) players$"#)]
async fn is_dragged_onto_the_players_set_apart(world: &mut WebWorld, name: String, list: String) {
    mouse_dragged(
        world,
        &row_named(world, &name),
        &rows_of(world, &list).first(),
    )
    .await;
}

// Whichever tab held it: a row held is let go the same way on each.
#[when(regex = r"^the (?:player|competition) is let go$")]
async fn it_is_let_go(world: &mut WebWorld) {
    mouse_let_go(world).await;
}

/// Drags `row` by its handle with the mouse, and lets it go on `onto`.
pub async fn mouse_dragged(world: &WebWorld, row: &Locator, onto: &Locator) {
    let (from, to) = drag_path(world, row, onto).await;
    mouse_held(world, from, to).await;
    mouse_let_go(world).await;
}

/// Holds `row` by its handle with the mouse over `onto`, without letting go.
pub async fn mouse_held_over(world: &WebWorld, row: &Locator, onto: &Locator) {
    let (from, to) = drag_path(world, row, onto).await;
    mouse_held(world, from, to).await;
}

// Chromium is told to behave as a touch screen, and a finger is put on the page through its own
// protocol, as `text_size.steps.rs` does, so that what is tried is what a finger does to the
// browser, scrolling and all, rather than events written for the page to receive.
async fn sent(session: &CDPSession, method: &str, params: Value) {
    session
        .send(method, Some(params))
        .await
        .unwrap_or_else(|failure| panic!("{method} was refused: {failure}"));
}

async fn touched(session: &CDPSession, kind: &str, x: f64, y: f64) {
    sent(
        session,
        "Input.dispatchTouchEvent",
        json!({ "type": kind, "touchPoints": [{ "x": x, "y": y, "id": 1 }] }),
    )
    .await;
}

/// Drags `row` by its handle with a finger, and lifts it from `onto`.
///
/// # Panics
///
/// Where the browser refuses to be a touch screen or to be touched.
pub async fn finger_dragged(world: &WebWorld, row: &Locator, onto: &Locator) {
    let ((x, y), to) = drag_path(world, row, onto).await;
    let session = world
        .context()
        .new_cdp_session(world.page())
        .await
        .expect("a session of the browser's protocol");
    sent(
        &session,
        "Emulation.setTouchEmulationEnabled",
        json!({ "enabled": true, "maxTouchPoints": 1 }),
    )
    .await;
    touched(&session, "touchStart", x, y).await;
    for step in 1..=STEPS {
        let at = y + (to - y) * f64::from(step) / f64::from(STEPS);
        touched(&session, "touchMove", x, at).await;
    }
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchEnd", "touchPoints": [] }),
    )
    .await;
    session.detach().await.expect("the session let go of");
}

/// How many handles `row` offers, once the row itself is there.
async fn handles_on(row: &Locator, what: &str) -> Result<usize, String> {
    match read(row.count().await, "The rows could not be counted")? {
        1 => read(
            handle_in(row).count().await,
            "The handles could not be counted",
        ),
        count => Err(format!("There are {count} rows of {what}.")),
    }
}

/// Checks that `row`, called `what`, offers a handle to drag it by where `can`, and none where
/// not, once the tab has settled.
pub async fn draggable(world: &WebWorld, row: &Locator, what: &str, can: bool) {
    eventually(world, || async {
        let handles = handles_on(row, what).await?;
        match (handles, can) {
            (1, true) | (0, false) => Ok(()),
            (handles, _) => Err(format!("{what} has {handles} handles to drag by.")),
        }
    })
    .await;
}

/// The handle `row` is dragged by, once it is there.
async fn handle_of(world: &WebWorld, row: &Locator) -> Locator {
    let handle = handle_in(row);
    eventually(world, || attached_within(&handle, 500.0)).await;
    handle
}

/// Checks that the handle of `row` is not read out.
pub async fn handle_hidden(world: &WebWorld, row: &Locator) {
    let hidden = handle_of(world, row)
        .await
        .get_attribute("aria-hidden")
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be read: {failure}"));
    assert_eq!(hidden.as_deref(), Some("true"), "The handle is read out.");
}

/// Checks that the handle of `row` is not a stop of the keyboard's: what is focusable has a place
/// in the order Tab goes in.
pub async fn handle_out_of_reach(world: &WebWorld, row: &Locator) {
    let handle = handle_of(world, row).await;
    let reached: bool = read(
        handle
            .evaluate("(element) => element.tabIndex >= 0", ())
            .await,
        "The handle could not be asked",
    )
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(!reached, "The handle can be reached from the keyboard.");
}

/// What the handle of `row`, called `what`, says when pointed at.
pub async fn said_when_pointed_at(world: &WebWorld, row: &Locator, what: &str) -> String {
    handle_of(world, row)
        .await
        .get_attribute("title")
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be read: {failure}"))
        .unwrap_or_else(|| panic!("The handle to drag {what} says nothing when pointed at."))
}

/// Checks that what the handle of `row`, called `what`, says when pointed at is in the test
/// locale.
pub async fn said_in_the_test_locale(world: &WebWorld, row: &Locator, what: &str) {
    let said = said_when_pointed_at(world, row, what).await;
    assert!(is_marked(&said), "The handle says {said:?}.");
}

/// Checks that the handle of `row` is at least `pixels` tall.
pub async fn handle_tall_enough(world: &WebWorld, row: &Locator, pixels: i32) {
    let found = handle_of(world, row)
        .await
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be measured: {failure}"))
        .expect("The handle is not laid out.");
    assert!(
        found.height >= f64::from(pixels),
        "The handle is {} pixels tall.",
        found.height
    );
}
