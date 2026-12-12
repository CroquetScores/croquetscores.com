//! The steps that type into a dialog's fields, send it, and read what each field then holds and
//! says (`specs/web-units/common/dialog/dialog.steps.ts`). Here rather than with one feature's
//! steps, since a form's feature and the dialog's both say them; what only `dialog.feature` says of
//! a field, how it is drawn, comes with that feature.
//!
//! A field is found as a reader finds it: by the words of its label, with the test locale's marks
//! taken off, so that a field is named the same way in a scenario whatever language the page is
//! in, and then by that label as assistive technology finds it. A hidden input is never one, since
//! it is not a field a reader sees or types into.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use serde::Deserialize;

use crate::browser::Browsing;
use crate::scenario_languages::{CLOSES, OPENS, unmarked};

const DIALOG: &str = "section.dialog";
const SUBMIT: &str = r#".dialog-buttons button[type="submit"]"#;

/// Each field's label as the page writes it: the words in the label that are not the input.
const LABELS: &str = r#"() => [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {
  const label = input.labels && input.labels[0];
  if (!label) return null;
  const text = [...label.children].find((child) => !child.contains(input)) || label;
  return text.textContent.trim();
})"#;

/// "the start field" is the field whose label reads "Start".
///
/// # Panics
///
/// Where the dialog has no fields, where none of its fields is labelled `field`, or where the page
/// cannot be asked, as `Browsing::evaluate` says.
async fn input_of(browsing: &Browsing, field: &str) -> Locator {
    let labels: Vec<Option<String>> = browsing.evaluate(LABELS, &()).await;
    assert!(!labels.is_empty(), "The dialog has no fields.");
    let label = labels
        .into_iter()
        .flatten()
        .find(|label| unmarked(label).to_lowercase() == field.to_lowercase())
        .unwrap_or_else(|| panic!("The dialog has no {field} field."));
    browsing.page.locator(DIALOG).get_by_label(&label, true)
}

/// The value of `attribute` on the field labelled `field`, where it has one.
///
/// # Panics
///
/// As `input_of` does: where the dialog has no field labelled `field`; or where the field cannot
/// be read.
async fn attribute_of(browsing: &Browsing, field: &str, attribute: &str) -> Option<String> {
    input_of(browsing, field)
        .await
        .get_attribute(attribute)
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be read: {failure}"))
}

/// What the field labelled `field` holds.
///
/// # Panics
///
/// As `input_of` does: where the dialog has no field labelled `field`; or where the field cannot
/// be read.
async fn value_of(browsing: &Browsing, field: &str) -> String {
    input_of(browsing, field)
        .await
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be read: {failure}"))
}

/// Sends the dialog by its submit button, and waits for the answer to load.
///
/// # Panics
///
/// Where the dialog's submit button cannot be clicked, or the answer does not load.
#[given("the dialog is submitted")]
#[when("the dialog is submitted")]
async fn the_dialog_is_submitted(browsing: &mut Browsing) {
    browsing
        .page
        .locator(SUBMIT)
        .click(None)
        .await
        .expect("the dialog submitted");
    browsing
        .page
        .wait_for_load_state(None)
        .await
        .expect("the answer loaded");
}

/// Types `text` into the field labelled `field`.
///
/// # Panics
///
/// Where the dialog has no field labelled `field`, or the field cannot be typed in.
#[given(regex = r#"^"([^"]*)" is typed into the (.+) field$"#)]
async fn is_typed_into_the_field(browsing: &mut Browsing, text: String, field: String) {
    input_of(browsing, &field)
        .await
        .fill(&text, None)
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be typed in: {failure}"));
}

/// Checks that the field labelled `field` says what is in it is wrong, or, with `not`, that it
/// does not.
///
/// # Panics
///
/// Where the field is marked as wrong and the scenario expects it not to be, or the other way
/// about, or where the dialog has no field labelled `field`.
#[then(regex = r"^the (.+) field is (not )?marked as wrong$")]
async fn the_field_is_marked_as_wrong(browsing: &mut Browsing, field: String, not: String) {
    let invalid = attribute_of(browsing, &field, "aria-invalid").await;
    assert_eq!(
        invalid.as_deref() == Some("true"),
        not.is_empty(),
        "The {field} field says aria-invalid={invalid:?}."
    );
}

/// Checks that the field labelled `field` points to no message.
///
/// # Panics
///
/// Where the field has a message, or the dialog has no field labelled `field`.
#[then(regex = r"^the (.+) field has no message$")]
async fn the_field_has_no_message(browsing: &mut Browsing, field: String) {
    assert_eq!(
        attribute_of(browsing, &field, "aria-describedby").await,
        None,
        "The {field} field has a message."
    );
}

/// Checks that the field labelled `field` holds `value`.
///
/// # Panics
///
/// Where the field holds anything else, or the dialog has no field labelled `field`.
#[then(regex = r#"^the (.+) field holds "([^"]*)"$"#)]
async fn the_field_holds(browsing: &mut Browsing, field: String, value: String) {
    assert_eq!(value_of(browsing, &field).await, value);
}

/// Checks that nothing is in the field labelled `field`.
///
/// # Panics
///
/// Where something is in the field, or the dialog has no field labelled `field`.
#[then(regex = r"^the (.+) field is empty$")]
async fn the_field_is_empty(browsing: &mut Browsing, field: String) {
    assert_eq!(value_of(browsing, &field).await, "");
}

/// What each field in the dialog shows and announces beneath itself.
#[derive(Debug, Deserialize)]
struct FieldSeen {
    name: String,
    invalid: bool,
    message: Option<String>,
    #[serde(rename = "describedBy")]
    described_by: Vec<String>,
}

const FIELDS: &str = r#"() => [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {
  const field = input.closest(".field");
  const message = field && field.querySelector(".field-message");
  const describedBy = (input.getAttribute("aria-describedby") || "")
    .split(/\s+/)
    .filter(Boolean)
    .map((id) => document.getElementById(id))
    .filter(Boolean)
    .map((element) => element.textContent.trim());
  return {
    name: input.name,
    invalid: input.getAttribute("aria-invalid") === "true",
    message: message ? message.textContent.trim() : null,
    describedBy,
  };
})"#;

/// What each field in the dialog shows and announces.
///
/// # Panics
///
/// Where the dialog has no fields, or the page cannot be asked, as `Browsing::evaluate` says.
async fn fields_of(browsing: &Browsing) -> Vec<FieldSeen> {
    let seen: Vec<FieldSeen> = browsing.evaluate(FIELDS, &()).await;
    assert!(!seen.is_empty(), "The dialog has no fields.");
    seen
}

/// Checks that no field in the dialog shows a message beneath it.
///
/// # Panics
///
/// Where a field shows a message, or the dialog has no fields.
#[then("no field in the dialog has a message")]
async fn no_field_has_a_message(browsing: &mut Browsing) {
    for field in fields_of(browsing).await {
        assert_eq!(
            field.message, None,
            "The {} field has a message.",
            field.name
        );
    }
}

/// Checks that no field in the dialog says what is in it is wrong.
///
/// # Panics
///
/// Where a field is marked as wrong, or the dialog has no fields.
#[then("no field in the dialog is marked as wrong")]
async fn no_field_is_marked_as_wrong(browsing: &mut Browsing) {
    for field in fields_of(browsing).await {
        assert!(
            !field.invalid,
            "The {} field says what is in it is wrong before anything has been typed.",
            field.name
        );
    }
}

// Only the fields that have a message, which a form shows only where something needs attention.
// A dialog showing none has nothing for this to judge, and says so rather than passing over an
// empty list.
/// Checks that every field showing a message announces it, as assistive technology reads it.
///
/// # Panics
///
/// Where no field in the dialog shows a message, or where one shows a message it does not
/// announce.
#[then("every message in the dialog is announced with its field")]
async fn every_message_is_announced(browsing: &mut Browsing) {
    let shown: Vec<FieldSeen> = fields_of(browsing)
        .await
        .into_iter()
        .filter(|field| field.message.is_some())
        .collect();
    assert!(!shown.is_empty(), "No field in the dialog has a message.");
    for field in shown {
        let message = field.message.unwrap_or_default();
        assert!(
            field.described_by.contains(&message),
            "The {} field does not announce \"{message}\".",
            field.name
        );
    }
}

/// Where in the dialog the input is whose label, its marks taken off, reads `field`, as a function
/// of the page given that name: for a step that has to reach the input itself.
pub const INPUT_LABELLED: &str = r#"(wanted) => {
  const unmark = (text) => text.split(OPENS).join("").split(CLOSES).join("");
  return [...document.querySelectorAll("section.dialog input")].find(
    (candidate) => unmark(candidate.labels?.[0]?.textContent ?? "").trim().toLowerCase() === wanted,
  );
}"#;

/// `INPUT_LABELLED`, with the test locale's marks written into it.
pub fn input_labelled() -> String {
    INPUT_LABELLED
        .replace("OPENS", &serde_json::to_string(OPENS).expect("text"))
        .replace("CLOSES", &serde_json::to_string(CLOSES).expect("text"))
}
