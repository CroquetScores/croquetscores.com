//! The steps of `form.feature`, carried out in a browser against `rust/crates/web/src/form.rs` and
//! what of `dialog.rs` a form needs, by way of an example form served on a socket of its own. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
//!
//! The files of the support are included under names no steps beneath the web tier say of their
//! own, since the check that nothing beneath names the web tier (`layers.feature`) counts every
//! module a runner of the web tier's has as the web tier's, wherever its file is.
#![warn(clippy::pedantic)]
#[path = "support/autofocus.rs"]
mod autofocus;
#[path = "support/browser.rs"]
mod browser;
#[path = "support/dialog_fields.rs"]
mod dialog_fields;
#[path = "support/example_failures.rs"]
mod example_failures;
#[path = "support/example_form.rs"]
mod example_form;
// The example range is the application's own, so that the example form's start, end and step
// break the rules they break in the validator's features.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "support/languages.rs"]
#[allow(dead_code)]
mod scenario_languages;
#[path = "support/reader.rs"]
#[allow(dead_code)]
mod scenario_reader;

use std::collections::HashMap;

use autofocus::autofocus_settled;
use browser::Browsing;
use cucumber::{World as _, given, then, when};
use dialog_fields::input_labelled;
use example_form::{
    EXAMPLE_FORM_PATH, EXAMPLE_FORM_REFUSED_PATH, EXAMPLE_FORM_WITH_NOTICE_PATH, example_site,
};
use playwright_rs::protocol::FetchOptions;
use scenario_languages::ENGLISH_FOR_SCENARIOS;
use serde::Deserialize;
use serde_json::json;

/// Opens the example form with a notice above it.
///
/// # Panics
///
/// As `Browsing::open` does: where the form could not be opened.
#[given("the example form is open with a notice")]
#[when("the example form is opened with a notice")]
async fn the_example_form_is_open_with_a_notice(browsing: &mut Browsing) {
    browsing.open(EXAMPLE_FORM_WITH_NOTICE_PATH).await;
}

/// Opens the example form as it is shown once it has been refused.
///
/// # Panics
///
/// As `Browsing::open` does: where the form could not be opened.
#[when("the example form is opened already refused")]
async fn the_example_form_is_opened_already_refused(browsing: &mut Browsing) {
    browsing.open(EXAMPLE_FORM_REFUSED_PATH).await;
}

/// A second input under the field's name, as a page that had been tampered with, or a form written
/// with one name twice, would send. Hidden, so that the field the reader sees and types into is
/// still the one its label names.
///
/// # Panics
///
/// Where the dialog has no such field, or the page cannot be asked.
#[given(regex = r"^the form sends the (.+) field twice$")]
async fn the_form_sends_the_field_twice(browsing: &mut Browsing, field: String) {
    let added: bool = browsing
        .evaluate(
            &format!(
                r#"(wanted) => {{
  const input = ({})(wanted);
  if (!input || !input.form) return false;
  const again = document.createElement("input");
  again.type = "hidden";
  again.name = input.name;
  again.value = "again";
  input.form.append(again);
  return true;
}}"#,
                input_labelled()
            ),
            &field.to_lowercase(),
        )
        .await;
    assert!(added, "The dialog has no {field} field.");
}

/// Sent as something other than a browser would send from the form: a body of JSON with a number,
/// a list, nothing and a yes-or-no under the fields' names. The page that comes back is put in
/// front of the browser, so that the steps that read a form can read this one.
///
/// # Panics
///
/// Where the body cannot be sent, or the answer cannot be read or shown.
#[when("a body that is not a form's is sent to the example form")]
async fn a_body_that_is_not_a_forms_is_sent(browsing: &mut Browsing) {
    let body = json!({ "start": 1, "end": [2, 3], "step": null, "passphrase": true });
    let options = FetchOptions::builder()
        .headers(HashMap::from([(
            "content-type".to_owned(),
            "application/json".to_owned(),
        )]))
        .post_data(body.to_string())
        .build();
    let answer = browsing
        .context
        .request()
        .await
        .expect("the context's requests")
        .post(&format!("{}{EXAMPLE_FORM_PATH}", browsing.site), options)
        .await
        .expect("the body sent");
    browsing.answered_with(answer.status());
    let page = answer.text().await.expect("the answer read");
    browsing
        .page
        .set_content(&page, None)
        .await
        .expect("the answer shown");
}

/// Checks that the sender was answered with the form, refused.
///
/// # Panics
///
/// Where the answer's status is not 422, or the page shown does not have one dialog.
#[then("the sender is answered with the form, refused")]
async fn the_sender_is_answered_with_the_form_refused(browsing: &mut Browsing) {
    assert_eq!(
        browsing.arrived_with().await,
        Some(422),
        "The form was not answered as refused."
    );
    assert_eq!(
        dialogs_on(browsing).await,
        1,
        "The sender was not answered with the form."
    );
}

/// How many dialogs the page shows.
///
/// # Panics
///
/// Where the dialogs cannot be counted.
async fn dialogs_on(browsing: &Browsing) -> usize {
    browsing
        .page
        .locator("section.dialog")
        .count()
        .await
        .expect("the dialogs counted")
}

/// The words English has for a rule, found by the rule's code. These scenarios run in English; the
/// ones about every word being in the reader's language are with the language feature.
///
/// # Panics
///
/// Where English has no words for `code`.
fn words_for(code: &str) -> String {
    ENGLISH_FOR_SCENARIOS
        .words
        .get(code)
        .unwrap_or_else(|| panic!("English has no words for {code}."))
        .clone()
}

/// Shown again, on the page it was sent from, and refused: answered as the caller's mistake rather
/// than as the page it asked for.
///
/// # Panics
///
/// Where the page is not the example form, or it does not have one dialog, or the answer's status
/// is not 422.
#[then("the form is shown again as refused")]
async fn the_form_is_shown_again_as_refused(browsing: &mut Browsing) {
    let shown = url::Url::parse(&browsing.page.url()).expect("the page's address");
    assert_eq!(shown.path(), EXAMPLE_FORM_PATH);
    assert_eq!(
        dialogs_on(browsing).await,
        1,
        "There is no dialog on the page."
    );
    assert_eq!(
        browsing.arrived_with().await,
        Some(422),
        "The form was not answered as refused."
    );
}

/// Beneath the field, found by what the field announces, so that a message drawn beneath it and
/// not tied to it does not count. A field that broke more than one rule says each, on a line of its
/// own.
///
/// # Panics
///
/// As `Browsing::evaluate` does: where the page cannot be asked.
async fn messages_beneath(browsing: &Browsing, field: &str) -> Option<Vec<String>> {
    browsing
        .evaluate(
            &format!(
                r#"(wanted) => {{
  const input = ({})(wanted);
  const id = input?.getAttribute("aria-describedby");
  const message = id ? document.getElementById(id) : null;
  if (!message) return null;
  const spans = [...message.querySelectorAll("span")];
  return (spans.length > 0 ? spans : [message]).map((line) => line.textContent.trim());
}}"#,
                input_labelled()
            ),
            &field.to_lowercase(),
        )
        .await
}

/// Checks that the field says the message for the rule with `code` beneath it.
///
/// # Panics
///
/// Where the field says nothing, or does not say that message, or English has no words for `code`,
/// or the page cannot be asked.
#[then(regex = r#"^the (.+) field says the message for "([^"]*)"$"#)]
async fn the_field_says_the_message_for(browsing: &mut Browsing, field: String, code: String) {
    let lines = messages_beneath(browsing, &field)
        .await
        .unwrap_or_else(|| panic!("The {field} field says nothing."));
    assert!(
        lines.contains(&words_for(&code)),
        "The {field} field says {lines:?}."
    );
}

// How many it says, rather than which: two rules with no words are the same sentence, and a field
// saying it twice is what this is here to catch.
/// Checks that the field says one message beneath it.
///
/// # Panics
///
/// Where the field says nothing, or says more than one message, or the page cannot be asked.
#[then(regex = r"^the (.+) field says one message$")]
async fn the_field_says_one_message(browsing: &mut Browsing, field: String) {
    let lines = messages_beneath(browsing, &field)
        .await
        .unwrap_or_else(|| panic!("The {field} field says nothing."));
    assert_eq!(lines.len(), 1, "The {field} field says {lines:?}.");
}

#[derive(Debug, Deserialize)]
struct Above {
    said: Vec<String>,
    bottom: f64,
    #[serde(rename = "firstField")]
    first_field: f64,
}

/// Above the fields: said in what is above them, and ending before the first of them begins.
///
/// # Panics
///
/// Where nothing is said above the fields, or it does not say the message for `code`, or it does
/// not end before the first field begins, or English has no words for `code`, or the
/// page cannot be asked.
#[then(regex = r#"^the message for "([^"]*)" is above the fields$"#)]
async fn the_message_is_above_the_fields(browsing: &mut Browsing, code: String) {
    let above: Option<Above> = browsing
        .evaluate(
            r#"() => {
  const problems = document.querySelector("section.dialog #dialog-problems");
  const first = document.querySelector("section.dialog .field");
  if (!problems || !first) return null;
  return {
    said: [...problems.querySelectorAll("p")].map((p) => p.textContent.trim()),
    bottom: problems.getBoundingClientRect().bottom,
    firstField: first.getBoundingClientRect().top,
  };
}"#,
            &(),
        )
        .await;
    let above = above.expect("Nothing is said above the fields.");
    assert!(
        above.said.contains(&words_for(&code)),
        "Above the fields says {:?}.",
        above.said
    );
    assert!(
        above.bottom <= above.first_field + 0.5,
        "What is said is not above the fields."
    );
}

/// The id of what has the focus, once the browser has moved it where it will.
///
/// # Panics
///
/// As `Browsing::evaluate` does: where the page cannot be asked.
async fn focused_id(browsing: &Browsing) -> Option<String> {
    autofocus_settled(browsing).await;
    browsing
        .evaluate(
            "() => document.activeElement && document.activeElement.id",
            &(),
        )
        .await
}

/// Checks that the reader is taken to the notice.
///
/// # Panics
///
/// Where the focus is anywhere else, or the page cannot be asked.
#[then("the reader is taken to the notice")]
async fn the_reader_is_taken_to_the_notice(browsing: &mut Browsing) {
    let focused = focused_id(browsing).await;
    assert_eq!(
        focused.as_deref(),
        Some("dialog-notice"),
        "The reader was taken to {focused:?}."
    );
}

/// Nothing on the page has the focus, so a reader starts from the top of it.
///
/// # Panics
///
/// Where something on the page has the focus, or the page cannot be asked.
#[then("the reader is taken nowhere")]
async fn the_reader_is_taken_nowhere(browsing: &mut Browsing) {
    autofocus_settled(browsing).await;
    let focused: Option<String> = browsing
        .evaluate(
            "() => document.activeElement && document.activeElement !== document.body ? document.activeElement.id || document.activeElement.tagName : null",
            &(),
        )
        .await;
    assert_eq!(focused, None, "The reader was taken to {focused:?}.");
}

/// Checks that the reader is taken to the message above the fields.
///
/// # Panics
///
/// Where the focus is anywhere else, or the page cannot be asked.
#[then("the reader is taken to the message above the fields")]
async fn the_reader_is_taken_to_the_message_above_the_fields(browsing: &mut Browsing) {
    let focused = focused_id(browsing).await;
    assert_eq!(
        focused.as_deref(),
        Some("dialog-problems"),
        "The reader was taken to {focused:?}."
    );
}

/// Checks that the reader is taken to the field whose label reads `field`.
///
/// # Panics
///
/// Where the focus is anywhere else, or the page cannot be asked.
#[then(regex = r"^the reader is taken to the (.+) field$")]
async fn the_reader_is_taken_to_the_field(browsing: &mut Browsing, field: String) {
    autofocus_settled(browsing).await;
    let focused: Option<String> = browsing
        .evaluate(
            &format!(
                r#"() => {{
  const active = document.activeElement;
  if (!(active instanceof HTMLInputElement)) return null;
  const unmark = (text) => text.split({opens}).join("").split({closes}).join("");
  return unmark(active.labels?.[0]?.textContent ?? "").trim().toLowerCase();
}}"#,
                opens = json!(scenario_languages::OPENS),
                closes = json!(scenario_languages::CLOSES),
            ),
            &(),
        )
        .await;
    assert_eq!(
        focused.as_deref(),
        Some(field.to_lowercase().as_str()),
        "The reader was taken to {focused:?}."
    );
}

#[tokio::main]
async fn main() {
    browser::serve(example_site()).await;
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Six at a time, as the
    // TypeScript scenarios are run, each in a context of its own, which is closed once its
    // scenario is over, whether it passed or not. The browser is stopped first, whatever the run
    // said: `main` returning with it open never ends, and exiting with it open leaves it running.
    let writer = Browsing::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(6)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(browsing) = world {
                    browsing.close().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/form.feature"
        ))
        .await;
    browser::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
