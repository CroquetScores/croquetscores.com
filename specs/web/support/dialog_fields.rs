//! What a dialog's fields hold and say, and pressing it to send, as a reader does: a field is
//! found by the label a reader sees, spelled as the dialog spells it, as assistive technology
//! finds one, and what is said beneath it is what it is announced with. The TypeScript harness's
//! was `specs/web/support/dialogFields.ts`.
use cucumber::{given, then, when};
use serde::Deserialize;
use url::Url;

use super::languages::{CLOSES, OPENS, unmarked};
use super::marks::unmarked_within;
use super::world::WebWorld;

#[given("the dialog is submitted")]
#[when("the dialog is submitted")]
async fn the_dialog_is_submitted(world: &mut WebWorld) {
    let page = world.page();
    page.locator(r#".dialog-buttons button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be submitted: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("Escape is pressed")]
async fn escape_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .keyboard()
        .press("Escape", None)
        .await
        .unwrap_or_else(|failure| panic!("Escape could not be pressed: {failure}"));
}

/// JSON, which is a value in a script's own language, so that what is written into a script is
/// read as data.
fn as_script(value: &str) -> String {
    serde_json::to_string(value).expect("a string written as JSON")
}

// The input whose label reads as `field` does, with the test locale's marks taken off and the
// case ignored, as a reader would find it.
fn input_by_label(field: &str) -> String {
    format!(
        r#"(() => {{
  const unmark = (text) => text.split({opens}).join("").split({closes}).join("");
  const wanted = {wanted};
  return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].find(
    (candidate) => unmark(candidate.labels?.[0]?.textContent ?? "").trim().toLowerCase() === wanted,
  );
}})()"#,
        opens = as_script(OPENS),
        closes = as_script(CLOSES),
        wanted = as_script(&field.to_lowercase()),
    )
}

/// What the field labelled `field` holds, or nothing where the dialog has no such field.
async fn value_of(world: &WebWorld, field: &str) -> Option<String> {
    world
        .page()
        .evaluate::<(), Option<String>>(
            &format!(
                r"(() => {{
      const input = {};
      return input ? input.value : null;
    }})()",
                input_by_label(field)
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

#[then(regex = r#"^the (.+) field holds "([^"]*)"$"#)]
async fn the_field_holds(world: &mut WebWorld, field: String, text: String) {
    let value = value_of(world, &field).await;
    let value = value.unwrap_or_else(|| panic!("The dialog has no {field} field."));
    assert_eq!(value, text);
}

// The words announced with the field and shown beneath it, a line for each.
async fn messages_beneath(world: &WebWorld, field: &str) -> Option<Vec<String>> {
    world
        .page()
        .evaluate::<(), Option<Vec<String>>>(
            &format!(
                r#"(() => {{
    const input = {};
    const id = input?.getAttribute("aria-describedby");
    const message = id ? document.getElementById(id) : null;
    if (!message) return null;
    const spans = [...message.querySelectorAll("span")];
    return (spans.length > 0 ? spans : [message]).map((line) => line.textContent.trim());
  }})()"#,
                input_by_label(field)
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

#[then(regex = r#"^the (.+) field says "([^"]*)"$"#)]
async fn the_field_says(world: &mut WebWorld, field: String, words: String) {
    let lines = messages_beneath(world, &field).await;
    let lines = lines.unwrap_or_else(|| panic!("The {field} field says nothing."));
    assert!(lines.contains(&words), "The {field} field says {lines:?}.");
}

/// That the dialog has one field labelled `label`, of the kind `kind`.
async fn asks_for(world: &WebWorld, label: &str, kind: &str, missing: &str) {
    let input = world
        .page()
        .locator("section.dialog")
        .get_by_label(label, true);
    assert_eq!(
        input.count().await.expect("the fields counted"),
        1,
        "{missing}"
    );
    assert_eq!(
        input
            .get_attribute("type")
            .await
            .expect("the field's kind read")
            .as_deref(),
        Some(kind)
    );
}

#[then("the dialog asks for an email address")]
async fn the_dialog_asks_for_an_email_address(world: &mut WebWorld) {
    asks_for(
        world,
        "Email address",
        "email",
        "The dialog has no field labelled Email address.",
    )
    .await;
}

#[then("the dialog asks for a password")]
async fn the_dialog_asks_for_a_password(world: &mut WebWorld) {
    asks_for(
        world,
        "Password",
        "password",
        "The dialog has no field labelled Password.",
    )
    .await;
}

/// What is said above a dialog's fields, where it ends, and where the first field begins.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Above {
    said: Vec<String>,
    bottom: f64,
    first_field: f64,
}

// Above the fields: said in what is above them, and ending before the first.
#[then(expr = "the message {string} is above the fields")]
async fn the_message_is_above_the_fields(world: &mut WebWorld, words: String) {
    let above: Option<Above> = world
        .page()
        .evaluate::<(), Option<Above>>(
            r#"(() => {
      const problems = document.querySelector("section.dialog #dialog-problems");
      const first = document.querySelector("section.dialog .field");
      if (!problems || !first) return null;
      return {
        said: [...problems.querySelectorAll("p")].map((p) => p.textContent.trim()),
        bottom: problems.getBoundingClientRect().bottom,
        firstField: first.getBoundingClientRect().top,
      };
    })()"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    let above = above.unwrap_or_else(|| panic!("Nothing is said above the fields."));
    assert!(
        above.said.contains(&words),
        "Above the fields says {:?}.",
        above.said
    );
    assert!(
        above.bottom <= above.first_field + 0.5,
        "What is said is not above the fields."
    );
}

#[then("every word in the dialog is in the test locale")]
async fn every_word_in_the_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "section.dialog", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

#[then(expr = "the page does not contain {string}")]
async fn the_page_does_not_contain(world: &mut WebWorld, words: String) {
    let content = world
        .page()
        .content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert!(!content.contains(&words), "The page holds {words}.");
}

/// `text` with every escape a percent sign begins read back as what it stands for, as
/// JavaScript's `decodeURIComponent` reads it. An escape that is not one is left as it is, where
/// `decodeURIComponent` would throw, since an address the browser is at was written by it.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escape = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        if let Some(byte) = escape {
            read.push(byte);
            at += 3;
        } else {
            read.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8_lossy(&read).into_owned()
}

#[then(expr = "the page's address does not contain {string}")]
async fn the_pages_address_does_not_contain(world: &mut WebWorld, words: String) {
    assert!(
        !decoded(&world.page().url()).contains(&words),
        "The address holds {words}."
    );
}

#[then("the dialog asks for a name")]
async fn the_dialog_asks_for_a_name(world: &mut WebWorld) {
    asks_for(world, "Name", "text", "The dialog has no field for a name.").await;
}

// The account's name is the account's own, typed into a field, so it is left out.
#[then("every word in the dialog but the account's name is in the test locale")]
async fn every_word_in_the_dialog_but_the_accounts_name(world: &mut WebWorld) {
    let stray = unmarked_within(world, "section.dialog", &["input"]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

// The account's own words are left out of what is read for marks.
#[then("every word on the profile page but the account's own is in the test locale")]
async fn every_word_on_the_profile_page_but_the_accounts_own(world: &mut WebWorld) {
    let stray = unmarked_within(world, "main", &[".profile-own"]).await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}"
    );
}

const BUTTONS: &str = ".dialog-buttons :is(a, button)";

#[then("the submit button is the first of the dialog's buttons")]
async fn the_submit_button_is_the_first_of_the_dialogs_buttons(world: &mut WebWorld) {
    let all = world.page().locator(BUTTONS);
    let count = all.count().await.expect("the buttons counted");
    assert!(count > 0, "The dialog has no buttons.");
    let first = all.nth(0);
    assert_eq!(
        first
            .get_attribute("type")
            .await
            .expect("the first button read")
            .as_deref(),
        Some("submit"),
        "The first button is not the submit button."
    );
    let pressed = first
        .bounding_box()
        .await
        .expect("the first button laid out")
        .expect("the first button drawn");
    for index in 1..count {
        let other = all
            .nth(i32::try_from(index).expect("a small number of buttons"))
            .bounding_box()
            .await
            .expect("a button laid out")
            .expect("a button drawn");
        assert!(
            pressed.y <= other.y + 0.5,
            "The submit button is shown beneath another button."
        );
    }
}

#[then("each of the dialog's buttons is as wide as the email address field")]
async fn each_of_the_dialogs_buttons_is_as_wide_as_the_email_address_field(world: &mut WebWorld) {
    let field = world
        .page()
        .locator(r#"section.dialog label.field-box[for="field-emailAddress"]"#)
        .first()
        .bounding_box()
        .await
        .expect("the email address field laid out")
        .unwrap_or_else(|| panic!("The email address field is not drawn."));
    let all = world
        .page()
        .locator(format!("section.dialog {BUTTONS}"))
        .all()
        .await
        .expect("the buttons found");
    assert!(!all.is_empty(), "The dialog has no buttons.");
    for button in all {
        let drawn = button
            .bounding_box()
            .await
            .expect("a button laid out")
            .unwrap_or_else(|| panic!("A button in the dialog is not drawn."));
        assert!(
            (drawn.width - field.width).abs() <= 0.5,
            "A button is {} pixels wide and the field {}.",
            drawn.width,
            field.width
        );
    }
}

// A cancel button is a way out of the form to the home page, whatever it says, or anything among
// the dialog's buttons that says Cancel, wherever it goes: either would be the button the rule
// says is not there.
#[then("the dialog has no cancel button")]
async fn the_dialog_has_no_cancel_button(world: &mut WebWorld) {
    let all = world
        .page()
        .locator(format!("section.dialog {BUTTONS}"))
        .all()
        .await
        .expect("the buttons found");
    assert!(!all.is_empty(), "The dialog has no buttons at all.");
    for button in all {
        let href = button.get_attribute("href").await.expect("a button read");
        let said = unmarked(&button.inner_text().await.expect("a button's words read"))
            .trim()
            .to_owned();
        assert_ne!(
            href.as_deref(),
            Some("/"),
            r#""{said}" goes to the home page."#
        );
        assert_ne!(said.to_lowercase(), "cancel", "A button says Cancel.");
    }
}

#[then(regex = r"^the (.+) field is empty$")]
async fn the_field_is_empty(world: &mut WebWorld, field: String) {
    let value = value_of(world, &field).await;
    let value = value.unwrap_or_else(|| panic!("The dialog has no {field} field."));
    assert_eq!(value, "");
}

#[then("the admin is shown")]
async fn the_admin_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), "/admin/");
}

// The account's address is filled into the words that say where a link will go, so it is read
// inside their marks with them, as any word filled in is; the step says it is left out, since that
// is what the scenario is about.
#[then("every word in the dialog but the account's own is in the test locale")]
async fn every_word_in_the_dialog_but_the_accounts_own(world: &mut WebWorld) {
    let stray = unmarked_within(world, "section.dialog", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}
