//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: the dialog
//! about byes.

use crate::support::browsing::page_reads::{attached_within, read, trimmed};
use crate::support::locales::words::words_for;
use crate::support::on_pages::modal_dialog::{dialog_of, opened};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};

use super::laid_out::box_of;
use super::opened::is_modal;
use super::what_it_says::all_marked;

// Over the player dialog, which stays open beneath it, so found by what it says rather than by
// being the dialog open.
const BYES_DIALOG: &str = "dialog[open]:has(.dialog-byes)";

fn byes_dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(BYES_DIALOG)
}

async fn byes_opened(world: &WebWorld) {
    byes_dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes is not open: {failure}"));
}

#[then("the dialog about byes is open")]
async fn the_dialog_about_byes_is_open(world: &mut WebWorld) {
    byes_opened(world).await;
}

#[then("the dialog about byes is not open")]
async fn the_dialog_about_byes_is_not_open(world: &mut WebWorld) {
    byes_dialog_of(world)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes stayed open: {failure}"));
}

#[then("the dialog about byes is announced as a modal dialog")]
async fn the_dialog_about_byes_is_announced_as_a_modal_dialog(world: &mut WebWorld) {
    byes_opened(world).await;
    assert!(
        is_modal(&byes_dialog_of(world)).await,
        "The dialog about byes is not announced as a modal dialog."
    );
}

#[then(expr = "the dialog about byes says the words for {string}")]
async fn the_dialog_about_byes_says_the_words_for(world: &mut WebWorld, key: String) {
    let words = words_for(&key);
    byes_opened(world).await;
    let said = byes_dialog_of(world)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes could not be read: {failure}"));
    assert!(said.contains(words), "The dialog says {said}.");
}

#[then(expr = "the dialog about byes offers {string} alone")]
async fn the_dialog_about_byes_offers_alone(world: &mut WebWorld, name: String) {
    byes_opened(world).await;
    let buttons = trimmed(
        byes_dialog_of(world)
            .locator("button")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The dialog about byes could not be read: {failure}")),
    );
    assert_eq!(buttons, [name]);
}

#[then("every word in the dialog about byes is in the test locale")]
async fn every_word_in_the_dialog_about_byes_is_in_the_test_locale(world: &mut WebWorld) {
    byes_opened(world).await;
    all_marked(world, BYES_DIALOG, &[]).await;
}

// What a field shows after the typing as the rest of what is offered (`modal_dialogs/player/`): the
// lighter part of the field, which is nothing the field holds, so that it is read from the page and
// not from the field.
fn rest(world: &WebWorld, label: &str) -> Locator {
    dialog_of(world)
        .get_by_label(label, true)
        .locator("xpath=ancestor::label[1]")
        .locator(".field-ghost-rest")
}

#[given(expr = "{string} is completed with {string}")]
#[then(expr = "{string} is completed with {string}")]
async fn is_completed_with(world: &mut WebWorld, label: String, words: String) {
    let world = &*world;
    eventually(world, || async {
        let found = rest(world, &label);
        attached_within(&found, 500.0).await?;
        let shown = read(found.text_content().await, "The field could not be read")?;
        if shown.as_deref() == Some(words.as_str()) {
            Ok(())
        } else {
            Err(format!("{label} is completed with {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is completed with nothing")]
async fn is_completed_with_nothing(world: &mut WebWorld, label: String) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rest(world, &label).count().await,
            "The field could not be read",
        )?;
        if count == 0 {
            Ok(())
        } else {
            Err(format!("{label} is completed with something."))
        }
    })
    .await;
}

#[when(expr = "the tab key is pressed in {string}")]
async fn the_tab_key_is_pressed_in(world: &mut WebWorld, label: String) {
    dialog_of(world)
        .get_by_label(&label, true)
        .press("Tab", None)
        .await
        .unwrap_or_else(|failure| panic!("Tab could not be pressed in {label}: {failure}"));
}

// The edge that matters is the top, since a dialog taller than the window scrolls within itself
// and its bottom is then the window's.
#[then(regex = r"^the (?:players|player) dialog's top is in the window$")]
async fn the_dialogs_top_is_in_the_window(world: &mut WebWorld) {
    opened(world).await;
    let top = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not drawn.")
        .y;
    assert!(top >= 0.0, "The dialog's top is {top} from the window's.");
}

// Only a little, so that the button the dialog is opened from is still in the window: pressing a
// button that is not scrolls the page back to it, and then the page is not scrolled when the
// dialog opens.
#[when(expr = "the page is scrolled down {int} pixels")]
async fn the_page_is_scrolled_down_pixels(world: &mut WebWorld, distance: u32) {
    world
        .page()
        .evaluate_expression(&format!("window.scrollTo(0, {distance})"))
        .await
        .unwrap_or_else(|failure| panic!("The page could not be scrolled: {failure}"));
}
