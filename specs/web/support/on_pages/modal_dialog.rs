//! The steps for a modal dialog (docs/STYLE.md section 5c), which more than one of the admin's
//! pages opens: the Managers and Scorers tabs ask in one before taking somebody off, and the
//! Players tab before archiving a player in competitions. Here rather than beside any one of them,
//! since they are the dialog's and not the page's.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};

use super::super::browsing::page_reads::said;
use super::super::locales::marks::unmarked_within;
use super::super::world::WebWorld;
use super::tournament_page::retried;

const OPEN: &str = "dialog[open]";
const BUTTONS: &str = ".dialog-buttons button";

/// The modal dialog that is open, if one is.
pub fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN)
}

/// A field of the open dialog, by the words it is labelled with, as the reader finds it.
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub fn field_of(world: &WebWorld, label: &str) -> Locator {
    dialog_of(world).get_by_label(label, true)
}

/// Where the open dialog says what became of what was asked of it.
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub fn status(world: &WebWorld) -> Locator {
    dialog_of(world).locator(r#"[role="status"]"#)
}

fn buttons_of(world: &WebWorld) -> Locator {
    dialog_of(world).locator(BUTTONS)
}

/// `source` written as Playwright reads a regular expression in a selector, between slashes, as
/// a `RegExp` is written when it is handed to `hasText`: a slash escaped as the expression's
/// own source escapes it, and quotes and `>>` escaped as Playwright escapes them, so that they
/// are read as part of the pattern.
pub fn pattern_in_selector(source: &str) -> String {
    let mut written = String::with_capacity(source.len() + 2);
    written.push('/');
    let mut escaping = false;
    for each in source.chars() {
        if !escaping && matches!(each, '/' | '"' | '\'' | '`') {
            written.push('\\');
        }
        escaping = !escaping && each == '\\';
        written.push(each);
    }
    written.push('/');
    written.replace(">>", r"\>\>")
}

/// Waits for a modal dialog to be open.
///
/// # Panics
///
/// Where none opens before Playwright stops waiting.
pub async fn opened(world: &WebWorld) {
    dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
}

async fn title_of(world: &WebWorld) -> String {
    dialog_of(world)
        .locator(".dialog-title")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's title could not be read: {failure}"))
        .trim()
        .to_owned()
}

async fn content_of(world: &WebWorld) -> String {
    dialog_of(world)
        .locator(".dialog-content")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's content could not be read: {failure}"))
}

#[then(expr = "the modal dialog titled {string} is open")]
async fn the_modal_dialog_titled_is_open(world: &mut WebWorld, title: String) {
    opened(world).await;
    assert_eq!(title_of(world).await, title);
}

#[then(
    regex = r"^(?:no modal dialog is|the (?:players|player|score|competition|team player|team|test|carry forward) dialog is not) open$"
)]
async fn no_modal_dialog_is_open(world: &mut WebWorld) {
    dialog_of(world)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("A modal dialog is still open: {failure}"));
}

// For where another dialog is meant to open in the one that is not, so that "no dialog is open"
// would be true only until it had: it waits for the dialog that is open, and then says what it is
// not.
#[then(expr = "the modal dialog is not titled {string}")]
async fn the_modal_dialog_is_not_titled(world: &mut WebWorld, title: String) {
    opened(world).await;
    assert_ne!(title_of(world).await, title);
}

#[then(expr = "the modal dialog names {string}")]
async fn the_modal_dialog_names(world: &mut WebWorld, name: String) {
    opened(world).await;
    let said = content_of(world).await;
    assert!(said.contains(&name), "The dialog says {said:?}.");
}

#[then(expr = "the modal dialog does not name {string}")]
async fn the_modal_dialog_does_not_name(world: &mut WebWorld, name: String) {
    opened(world).await;
    let said = content_of(world).await;
    assert!(!said.contains(&name), "The dialog says {said:?}.");
}

#[then(expr = "the modal dialog names {string} before {string}")]
async fn the_modal_dialog_names_before(world: &mut WebWorld, first: String, second: String) {
    opened(world).await;
    let said = content_of(world).await;
    let in_order = match (said.find(&first), said.find(&second)) {
        (Some(first_at), Some(second_at)) => first_at < second_at,
        _ => false,
    };
    assert!(in_order, "The dialog says {said:?}.");
}

const PLACES: [&str; 2] = ["first", "second"];

#[then(
    regex = r#"^the (?:modal|players|player|score|competition|team player|team|test|carry forward) dialog's (first|second) button is "([^"]*)"$"#
)]
async fn the_dialogs_button_is(world: &mut WebWorld, place: String, words: String) {
    opened(world).await;
    let all: Vec<String> = buttons_of(world)
        .all_inner_texts()
        .await
        .expect("the dialog's buttons read")
        .iter()
        .map(|each| each.trim().to_owned())
        .collect();
    let index = PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows");
    assert_eq!(
        all.get(index).map(String::as_str),
        Some(words.as_str()),
        "The buttons are {all:?}."
    );
}

/// The open dialog's button with `words`, waiting for a dialog to open. The words are read as a
/// pattern, the whole of the button's words and nothing more.
///
/// # Panics
///
/// Where no dialog opens.
pub async fn button_in_dialog(world: &WebWorld, words: &str) -> Locator {
    opened(world).await;
    world.page().locator(format!(
        "{OPEN} >> {BUTTONS} >> internal:has-text={}",
        pattern_in_selector(&format!("^{words}$"))
    ))
}

#[given(expr = "{string} is pressed in the modal dialog")]
#[when(expr = "{string} is pressed in the modal dialog")]
async fn is_pressed_in_the_modal_dialog(world: &mut WebWorld, words: String) {
    button_in_dialog(world, &words)
        .await
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be pressed: {failure}"));
}

/// Checks the button of the open dialog with `words` can be pressed, or, where the step says
/// `cannot`, that it cannot, waiting for the dialog to say so.
///
/// # Panics
///
/// Where no dialog opens, or the button is not as the step says in the time `retried` gives it.
#[then(regex = r#"^"([^"]*)" (can|cannot) be pressed in the modal dialog$"#)]
async fn can_be_pressed_in_the_modal_dialog(world: &mut WebWorld, words: String, can: String) {
    let button = button_in_dialog(world, &words).await;
    let (button, expected, words) = (&button, can == "can", &words);
    retried(|| async move {
        if said(button.is_enabled().await)? == expected {
            Ok(())
        } else {
            Err(format!("{words} is not as the scenario says."))
        }
    })
    .await;
}

// Somebody's name is theirs, and nobody's language; it is filled into the dialog's words, and
// read inside their marks with them. A competition's name is its manager's, and is listed in the
// dialog on its own.
#[then(
    regex = r"^every word in the modal dialog but the (?:scorer|manager|account)'s name is in the test locale$"
)]
async fn every_word_in_the_modal_dialog_but_the_name(world: &mut WebWorld) {
    opened(world).await;
    let stray = unmarked_within(world, OPEN, &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

#[then(
    "every word in the modal dialog but the player's and the competitions' names is in the test locale"
)]
async fn every_word_in_the_modal_dialog_but_the_names(world: &mut WebWorld) {
    opened(world).await;
    let stray = unmarked_within(world, OPEN, &["[data-names] li"]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}
