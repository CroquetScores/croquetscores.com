//! A button pressed twice by a hand too quick for the site, and how many changes the page asked
//! the site for because of it. Here rather than beside one feature, because every page that sends
//! a change passes over a second press until the first is done.

use cucumber::{given, then, when};
use playwright_rs::{AriaRole, Locator};

use super::modal_dialog::button_in_dialog;
use crate::support::browsing::matching::exact_role;
use crate::support::running::held_back::hold_back;
use crate::support::world::WebWorld;

/// Presses `button` twice before the page can draw anything between the two, which is quicker
/// than any hand: presses made one after the other by the scenario might each find the one before
/// it answered, and pass whether or not the second is passed over.
///
/// What the page sends is counted from then on, as it is sent, so that a second request is seen
/// without waiting for its answer.
///
/// # Panics
///
/// Where `button`, which a failure calls `called`, cannot be pressed.
pub async fn press_twice_at_once(button: &Locator, called: &str) {
    button
        .evaluate::<bool>(
            "(button) => {
                const changes = [];
                const send = window.fetch;
                window.changesAskedFor = changes;
                window.fetch = (asked, how) => {
                    const method = how?.method ?? 'GET';
                    if (method !== 'GET') changes.push(`${method} ${asked}`);
                    return send.call(window, asked, how);
                };
                button.click();
                button.click();
                return true;
            }",
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("{called} could not be pressed twice: {failure}"));
}

#[given(expr = "{string} is pressed twice at once")]
#[when(expr = "{string} is pressed twice at once")]
async fn is_pressed_twice_at_once(world: &mut WebWorld, words: String) {
    let button = world
        .page()
        .locator("main")
        .get_by_role(AriaRole::Button, Some(exact_role(&words)));
    press_twice_at_once(&button, &words).await;
}

#[given(expr = "{string} is pressed twice at once in the modal dialog")]
#[when(expr = "{string} is pressed twice at once in the modal dialog")]
async fn is_pressed_twice_at_once_in_the_modal_dialog(world: &mut WebWorld, words: String) {
    let button = button_in_dialog(world, &words).await;
    press_twice_at_once(&button, &words).await;
}

// Cloudflare's count of the pages read is sent in the same way as a change, from every public page
// and whenever it likes, and would be what was held back in place of what the reader asked for.
#[given("the answer to the next change is held back")]
async fn the_answer_to_the_next_change_is_held_back(world: &mut WebWorld) {
    hold_back(world, "POST", |path| !path.starts_with("/cdn-cgi/")).await;
}

#[then("the site was asked for one change")]
async fn the_site_was_asked_for_one_change(world: &mut WebWorld) {
    let changes: Vec<String> = world
        .page()
        .evaluate("window.changesAskedFor", ())
        .await
        .unwrap_or_else(|failure| panic!("What the page sent could not be read: {failure}"));
    assert_eq!(changes.len(), 1, "The site was asked for {changes:?}.");
}
