//! The steps of `sent_once.feature`: the button of a form pressed while the site has yet to
//! answer the press before.
//!
//! The browser takes nothing from the scenario while a page it has asked for is on its way, so
//! what is done to the page in that time is given to it beforehand, for it to do itself.
use std::time::Duration;

use cucumber::given;

use crate::support::running::held_back::has_been_answered;
use crate::support::world::WebWorld;

/// The button of the dialog being shown, since a page can hold others that are not open.
const DIALOGS_BUTTON: &str = r#"[...document.querySelectorAll('.dialog-buttons button[type="submit"]')]
    .find((button) => button.getClientRects().length > 0)"#;

/// Has the page do `first`, a press of `button` or the like, `button` being a script that finds it, and has the page do `then` a second later: long enough for the
/// first press to have left the browser, since a second before that would take its place and be
/// the only one the site was sent.
async fn do_and_then(world: &WebWorld, button: &str, first: &str, then: &str) {
    world
        .page()
        .evaluate::<bool>(
            &format!(
                r"(() => {{
                    const button = {button};
                    setTimeout(() => {{ {first} }});
                    setTimeout(() => {{ {then} }}, 1000);
                    return true;
                }})()"
            ),
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The button could not be pressed: {failure}"));
    has_been_answered(world).await;
    // The second for what comes after the press, and another for the site to have answered that,
    // were it asked: nothing on the page says that a press was passed over.
    tokio::time::sleep(Duration::from_secs(2)).await;
}

async fn press_and_then(world: &WebWorld, button: &str, then: &str) {
    do_and_then(world, button, "button.click();", then).await;
}

#[given("the dialog's button is pressed twice before the site has answered")]
async fn the_dialogs_button_is_pressed_twice_before_the_site_has_answered(world: &mut WebWorld) {
    press_and_then(world, DIALOGS_BUTTON, "button.click();").await;
}

// What a browser tells every page as it finishes loading, told here when the scenario wants it,
// since the pages the scenarios open load too quickly to be pressed before they have.
#[given("the dialog's button is pressed as the page loads and again once it has")]
async fn the_dialogs_button_is_pressed_as_the_page_loads_and_again_once_it_has(
    world: &mut WebWorld,
) {
    press_and_then(
        world,
        DIALOGS_BUTTON,
        r#"window.dispatchEvent(new PageTransitionEvent("pageshow", { persisted: false }));
           button.click();"#,
    )
    .await;
}

// As Ctrl and Enter send a comment, which names no button.
#[given("the dialog is sent from the keyboard and its button pressed before the site has answered")]
async fn the_dialog_is_sent_from_the_keyboard_and_its_button_pressed(world: &mut WebWorld) {
    do_and_then(
        world,
        DIALOGS_BUTTON,
        "button.form.requestSubmit();",
        "button.click();",
    )
    .await;
}

#[given("the dialog's button is pressed and the browser gives up on the answer")]
async fn the_dialogs_button_is_pressed_and_the_browser_gives_up_on_the_answer(
    world: &mut WebWorld,
) {
    press_and_then(world, DIALOGS_BUTTON, "window.stop();").await;
}

#[given(expr = "the theme {string} is pressed and the browser gives up on the answer")]
async fn the_theme_is_pressed_and_the_browser_gives_up_on_the_answer(
    world: &mut WebWorld,
    label: String,
) {
    let button = format!(
        "[...document.querySelectorAll('footer form.theme button')]
            .find((button) => button.textContent === {label:?})"
    );
    press_and_then(world, &button, "window.stop();").await;
}

// The browser the scenarios drive keeps no page to come back to, so the page is told what a
// browser that does keep one tells it.
#[given("the reader comes back to the page as it was left")]
async fn the_reader_comes_back_to_the_page_as_it_was_left(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<bool>(
            r#"window.dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }))"#,
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be come back to: {failure}"));
}
