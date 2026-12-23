//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: opened.

use crate::support::browsing::page_reads::{attached, read};
use crate::support::on_pages::modal_dialog::{dialog_of, opened};
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;
use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::ClickOptions;

use super::OPEN;

#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is open$"
)]
async fn the_dialog_is_open(world: &mut WebWorld) {
    opened(world).await;
}

pub(super) async fn is_modal(found: &Locator) -> bool {
    attached(found).await;
    found
        .evaluate("(element) => element.matches(':modal')", ())
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be asked: {failure}"))
}

// A <dialog> shown by showModal() is modal: the browser says so to a screen reader, and makes
// everything outside it unreachable.
#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is announced as a modal dialog$"
)]
async fn the_dialog_is_announced_as_a_modal_dialog(world: &mut WebWorld) {
    opened(world).await;
    assert!(
        is_modal(&dialog_of(world)).await,
        "The dialog is not announced as a modal dialog."
    );
}

#[then(
    regex = r#"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is named "([^"]*)"$"#
)]
async fn the_dialog_is_named(world: &mut WebWorld, name: String) {
    opened(world).await;
    let labelled_by = dialog_of(world)
        .get_attribute("aria-labelledby")
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"))
        .expect("The dialog is named by nothing.");
    let named = world
        .page()
        .locator(format!("#{labelled_by}"))
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("What names the dialog could not be read: {failure}"));
    assert_eq!(named.trim(), name);
}

#[then(
    regex = r#"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog asks for "([^"]*)"$"#
)]
async fn the_dialog_asks_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let world = &*world;
    // A field may arrive once the dialog has learned what it is for, as a test's group does once
    // the tournament has said what its format has.
    retried(|| async {
        let count = read(
            dialog_of(world).get_by_label(&label, true).count().await,
            "The dialog could not be read",
        )?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The dialog asks for {label} {count} times."))
        }
    })
    .await;
}

// The page beneath is inert while the dialog is open, so the name is pressed where it lies whether
// or not anything there will take it, and not waited on to become pressable, which it never will.
#[when("the site's name in the header is pressed")]
async fn the_sites_name_in_the_header_is_pressed(world: &mut WebWorld) {
    let _ = world
        .page()
        .locator("header .site-name")
        .click(Some(
            ClickOptions::builder().force(true).timeout(2000.0).build(),
        ))
        .await;
}

async fn active_element(world: &WebWorld) -> String {
    world
        .page()
        .evaluate::<String>("document.activeElement?.outerHTML ?? ''", ())
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

async fn focus_in_dialog(world: &WebWorld) -> bool {
    world
        .page()
        .evaluate::<bool>(
            &format!(
                "document.querySelector({})?.contains(document.activeElement) ?? false",
                serde_json::to_string(OPEN).expect("the selector written as JSON")
            ),
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

// Pressed until the focus is back where it started, and never more than the dialog has things to
// press twice over: a focus that leaves the dialog would otherwise go round the whole page first.
async fn go_round(world: &mut WebWorld, key: &str) {
    opened(world).await;
    let started_at = active_element(world).await;
    world.focus_never_left = Some(focus_in_dialog(world).await);
    for _ in 0..20 {
        world
            .page()
            .keyboard()
            .press(key, None)
            .await
            .unwrap_or_else(|failure| panic!("{key} could not be pressed: {failure}"));
        if !focus_in_dialog(world).await {
            world.focus_never_left = Some(false);
        }
        if active_element(world).await == started_at {
            return;
        }
    }
}

#[when("Tab is pressed until the focus comes round again")]
async fn tab_is_pressed_until_the_focus_comes_round_again(world: &mut WebWorld) {
    go_round(world, "Tab").await;
}

#[when("Shift and Tab are pressed until the focus comes round again")]
async fn shift_and_tab_are_pressed_until_the_focus_comes_round_again(world: &mut WebWorld) {
    go_round(world, "Shift+Tab").await;
}

#[then(
    regex = r"^the focus never left the (?:players|player|score|competition|team player|team|test|carry forward) dialog$"
)]
async fn the_focus_never_left_the_dialog(world: &mut WebWorld) {
    assert_eq!(
        world.focus_never_left,
        Some(true),
        "The focus left the dialog."
    );
}
