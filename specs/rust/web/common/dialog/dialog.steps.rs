//! The steps of `dialog.feature`: a dialog drawn in a page of its own (STYLE.md section 5c), its
//! shape, its colours and its fields, as the browser draws them.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cucumber::{then, when};
use playwright_rs::protocol::{
    CDPSession, ClickOptions, Position, ScreenshotClip, ScreenshotOptions,
};
use playwright_rs::{AriaRole, BoundingBox, Locator};
use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::support::languages::{CLOSES, OPENS, unmarked};
use crate::support::matching::exact_role;
use crate::support::world::WebWorld;

const DIALOG: &str = "section.dialog";
const TITLE: &str = ".dialog-title";
const CONTENT: &str = ".dialog-content";
const BUTTONS: &str = ".dialog-buttons :is(a, button)";
const SUBMIT: &str = r#".dialog-buttons button[type="submit"]"#;

/// `value` written as a string of JavaScript's own, so that a selector or a name a scenario gives
/// is never read as code.
fn quoted(value: &str) -> String {
    serde_json::to_string(value).expect("the text written as a string")
}

/// What the page's expression `expression` comes to.
async fn evaluated<T: serde::de::DeserializeOwned>(world: &WebWorld, expression: &str) -> T {
    world
        .page()
        .evaluate::<(), T>(expression, None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

// The expressions below run in the browser, where document exists, written out as text as the
// TypeScript harness writes them.
async fn style_of(world: &WebWorld, selector: &str, property: &str) -> String {
    evaluated(
        world,
        &format!(
            "getComputedStyle(document.querySelector({})).getPropertyValue({})",
            quoted(selector),
            quoted(property)
        ),
    )
    .await
}

// What a token actually paints, in whichever theme is in force. "The colour of the section
// navigation" is what --accent-strong is for, and reading it from a probe rather than from the
// bar itself means a page need not have a section bar to be compared with one.
async fn painted_by(world: &WebWorld, token: &str) -> String {
    evaluated(
        world,
        &format!(
            r#"(() => {{
    const probe = document.createElement("div");
    probe.style.background = "var({token})";
    document.body.append(probe);
    const colour = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return colour;
  }})()"#
        ),
    )
    .await
}

// WCAG 2.1 relative luminance and contrast ratio, from a computed colour.
fn luminance(colour: &str) -> f64 {
    let numbers: Vec<f64> = Regex::new(r"[\d.]+")
        .expect("the pattern")
        .find_iter(colour)
        .filter_map(|found| found.as_str().parse().ok())
        .collect();
    assert!(
        numbers.len() >= 3,
        "{colour} is not a colour this can read."
    );
    let channels: Vec<f64> = numbers[..3]
        .iter()
        .map(|value| {
            let channel = value / 255.0;
            if channel <= 0.039_28 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect();
    0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2]
}

fn contrast(first: &str, second: &str) -> f64 {
    let (one, other) = (luminance(first), luminance(second));
    let (lighter, darker) = if one >= other {
        (one, other)
    } else {
        (other, one)
    };
    (lighter + 0.05) / (darker + 0.05)
}

async fn box_of(world: &WebWorld, selector: &str) -> BoundingBox {
    world
        .page()
        .locator(selector)
        .first()
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("Nothing on the page matches {selector}."))
}

#[then("there is no panel on the page")]
async fn there_is_no_panel_on_the_page(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(".panel")
            .count()
            .await
            .expect("the page read"),
        0
    );
}

#[then("the dialog's title bar is above its content")]
async fn the_dialogs_title_bar_is_above_its_content(world: &mut WebWorld) {
    let bar = box_of(world, TITLE).await;
    let body = box_of(world, CONTENT).await;
    assert!(
        bar.y + bar.height <= body.y + 0.5,
        "The title bar does not end above the content."
    );
}

#[then("the dialog's buttons are below its content")]
async fn the_dialogs_buttons_are_below_its_content(world: &mut WebWorld) {
    let body = box_of(world, CONTENT).await;
    let row = box_of(world, ".dialog-buttons").await;
    assert!(
        row.y >= body.y + body.height - 0.5,
        "The buttons do not start below the content."
    );
}

#[then(expr = "the dialog is named {string}")]
async fn the_dialog_is_named(world: &mut WebWorld, name: String) {
    let named = world
        .page()
        .get_by_role(AriaRole::Region, Some(exact_role(&name)));
    assert_eq!(
        named.count().await.expect("the page read"),
        1,
        "No region is named {name}."
    );
    let class = named
        .get_attribute("class")
        .await
        .expect("the region read")
        .unwrap_or_default();
    assert!(
        class.split_whitespace().any(|each| each == "dialog"),
        "The region so named is not the dialog."
    );
}

#[then("the dialog has as much space to its left as to its right")]
async fn the_dialog_has_as_much_space_to_its_left_as_to_its_right(world: &mut WebWorld) {
    let shape = box_of(world, DIALOG).await;
    let width: f64 = evaluated(world, "document.documentElement.clientWidth").await;
    let left = shape.x;
    let right = width - (shape.x + shape.width);
    assert!(
        (left - right).abs() <= 1.0,
        "The dialog has {} pixels to its left and {} to its right.",
        left.round(),
        right.round()
    );
}

fn pixels(said: &str) -> f64 {
    // As Number.parseFloat reads "16px": the number it begins with.
    let number: String = said
        .trim()
        .chars()
        .take_while(|each| each.is_ascii_digit() || *each == '.' || *each == '-')
        .collect();
    number
        .parse()
        .unwrap_or_else(|_| panic!("{said} is not a length this can read."))
}

#[then("the dialog reaches from one side of the page's gutter to the other")]
async fn the_dialog_reaches_from_one_side_of_the_pages_gutter_to_the_other(world: &mut WebWorld) {
    let shape = box_of(world, DIALOG).await;
    let column = box_of(world, "main .page").await;
    let inset = pixels(&style_of(world, "main .page", "padding-left").await);
    let outset = pixels(&style_of(world, "main .page", "padding-right").await);
    assert!(
        (shape.x - (column.x + inset)).abs() <= 1.0,
        "The dialog does not start at the gutter."
    );
    assert!(
        (shape.x + shape.width - (column.x + column.width - outset)).abs() <= 1.0,
        "The dialog does not end at the gutter."
    );
}

#[then(expr = "the submit button is at least {int} pixels tall")]
async fn the_submit_button_is_at_least_pixels_tall(world: &mut WebWorld, pixels: u32) {
    let pressed = box_of(world, SUBMIT).await;
    assert!(
        pressed.height >= f64::from(pixels),
        "The submit button is {} pixels tall, and wanted {pixels}.",
        pressed.height.round()
    );
}

/// A button of the dialog, by its type and the colour it is drawn in.
#[derive(Deserialize)]
struct ButtonSeen {
    #[serde(rename = "type")]
    kind: Option<String>,
    colour: String,
}

#[then("no other button in the dialog shares the submit button's colour")]
async fn no_other_button_in_the_dialog_shares_the_submit_buttons_colour(world: &mut WebWorld) {
    let found: Vec<ButtonSeen> = evaluated(
        world,
        &format!(
            r#"[...document.querySelectorAll({})].map((element) => ({{
        type: element.getAttribute("type"),
        colour: getComputedStyle(element).backgroundColor,
      }}))"#,
            quoted(BUTTONS)
        ),
    )
    .await;
    let (pressed, others): (Vec<&ButtonSeen>, Vec<&ButtonSeen>) = found
        .iter()
        .partition(|button| button.kind.as_deref() == Some("submit"));
    assert_eq!(pressed.len(), 1, "There is not exactly one submit button.");
    assert!(
        !others.is_empty(),
        "There is no other button to compare with."
    );
    for other in others {
        assert_ne!(
            other.colour, pressed[0].colour,
            "Another button is the submit button's colour."
        );
    }
}

#[then("the dialog's title bar is the colour of the section navigation")]
async fn the_dialogs_title_bar_is_the_colour_of_the_section_navigation(world: &mut WebWorld) {
    assert_eq!(
        style_of(world, TITLE, "background-color").await,
        painted_by(world, "--accent-strong").await
    );
}

#[then("the dialog's content is white")]
async fn the_dialogs_content_is_white(world: &mut WebWorld) {
    assert_eq!(
        style_of(world, CONTENT, "background-color").await,
        "rgb(255, 255, 255)"
    );
}

#[then("the submit button is the colour of the section navigation")]
async fn the_submit_button_is_the_colour_of_the_section_navigation(world: &mut WebWorld) {
    assert_eq!(
        style_of(world, SUBMIT, "background-color").await,
        painted_by(world, "--accent-strong").await
    );
}

#[then("the submit button is lighter than the dialog's content")]
async fn the_submit_button_is_lighter_than_the_dialogs_content(world: &mut WebWorld) {
    let pressed = luminance(&style_of(world, SUBMIT, "background-color").await);
    let around = luminance(&style_of(world, CONTENT, "background-color").await);
    assert!(
        pressed > around,
        "The submit button is not lighter than the content around it."
    );
}

#[then(expr = "the dialog's title reads against its bar at no less than {float} to 1")]
async fn the_dialogs_title_reads_against_its_bar_at_no_less_than(world: &mut WebWorld, least: f64) {
    let ratio = contrast(
        &style_of(world, TITLE, "color").await,
        &style_of(world, TITLE, "background-color").await,
    );
    assert!(
        ratio >= least,
        "The title reads at {ratio:.2} to 1, and wanted {least}."
    );
}

#[then(
    expr = "the submit button stands out from the dialog's content at no less than {float} to 1"
)]
async fn the_submit_button_stands_out_from_the_dialogs_content_at_no_less_than(
    world: &mut WebWorld,
    least: f64,
) {
    let ratio = contrast(
        &style_of(world, SUBMIT, "background-color").await,
        &style_of(world, CONTENT, "background-color").await,
    );
    assert!(
        ratio >= least,
        "The submit button stands out at {ratio:.2} to 1, and wanted {least}."
    );
}

#[then(expr = "the submit button's label reads against it at no less than {float} to 1")]
async fn the_submit_buttons_label_reads_against_it_at_no_less_than(
    world: &mut WebWorld,
    least: f64,
) {
    let ratio = contrast(
        &style_of(world, SUBMIT, "color").await,
        &style_of(world, SUBMIT, "background-color").await,
    );
    assert!(
        ratio >= least,
        "The label reads at {ratio:.2} to 1, and wanted {least}."
    );
}

/// Where something is drawn, as the page measures it. The page gives its width too, which no step
/// here asks, so it is left unread.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Rect {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    height: f64,
}

/// What a field in the dialog shows and announces. The page says more of it, the message beneath
/// it and what it is described by, than any step here asks.
#[derive(Deserialize)]
struct FieldSeen {
    name: String,
    // Whether the input says what is in it is wrong.
    invalid: bool,
}

// How a field is found in the page, written once for every step that looks: by what is drawn and
// by the input's own label rather than by class names, and never a hidden input, which is not a
// field a reader sees or types into; so that steps cannot come to disagree about what the field
// is, and so that a field drawn some other way fails however tidy the markup around it looks.
const LOOKING: &str = r#"
  const rect = (element) => {
    const r = element.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  // What a reader sees as the field: the nearest thing around the input that
  // draws a border.
  const boxOf = (input) => {
    let box = input;
    while (box && parseFloat(getComputedStyle(box).borderTopWidth) === 0) box = box.parentElement;
    return box;
  };
  // The label is the box around the field, so what is measured is the element
  // in it that holds its text: the one that does not hold the input.
  const labelTextOf = (input) => {
    const label = input.labels && input.labels[0];
    if (!label) return null;
    return [...label.children].find((child) => !child.contains(input)) || label;
  };
  // What is painted behind an element: its own background, or, where it has
  // none, the first thing around it that has one.
  const behind = (element) => {
    let back = element;
    while (back && ["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle(back).backgroundColor)) back = back.parentElement;
    return back ? getComputedStyle(back).backgroundColor : null;
  };
"#;

/// Everything each field in the dialog shows and announces beneath itself.
async fn fields_of(world: &WebWorld) -> Vec<FieldSeen> {
    let seen: Vec<FieldSeen> = evaluated(
        world,
        &format!(
            r#"(() => {{
    {LOOKING}
    return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {{
      const box = boxOf(input);
      const field = input.closest(".field");
      const message = field && field.querySelector(".field-message");
      const describedBy = (input.getAttribute("aria-describedby") || "")
        .split(/\s+/)
        .filter(Boolean)
        .map((id) => document.getElementById(id))
        .filter(Boolean)
        .map((element) => element.textContent.trim());
      return {{
        name: input.name,
        box: box ? rect(box) : null,
        invalid: input.getAttribute("aria-invalid") === "true",
        message: message
          ? {{
              text: message.textContent.trim(),
              rect: rect(message),
              weight: getComputedStyle(message).fontWeight,
              colour: getComputedStyle(message).color,
              background: behind(message),
            }}
          : null,
        describedBy,
      }};
    }});
  }})()"#
        ),
    )
    .await;
    assert!(!seen.is_empty(), "The dialog has no fields.");
    seen
}

/// A point on the page, as the page measures it.
#[derive(Deserialize)]
struct Point {
    x: f64,
    y: f64,
}

#[when("the field's border is pressed where nothing can be typed")]
async fn the_fields_border_is_pressed_where_nothing_can_be_typed(world: &mut WebWorld) {
    // The corner of whatever draws the border, found the same way a reader finds the field, by
    // what is drawn, not by what it is called. Inside the border, and outside both the label's
    // text and the input.
    let corner: Point = evaluated(
        world,
        &format!(
            r#"(() => {{
        {LOOKING}
        const r = rect(boxOf(document.querySelector("section.dialog input")));
        return {{ x: r.left + 2, y: r.top + 2 }};
      }})()"#
        ),
    )
    .await;
    world
        .page()
        .mouse()
        .click(corner.x, corner.y, None)
        .await
        .expect("the field's border pressed");
}

#[then("the field it names is focused")]
async fn the_field_it_names_is_focused(world: &mut WebWorld) {
    let focused: String = evaluated(
        world,
        r#"(() => {
      const active = document.activeElement;
      if (!active) return "";
      return active.tagName.toLowerCase() + ":" + (active.getAttribute("name") || "");
    })()"#,
    )
    .await;
    let first = world
        .page()
        .locator("section.dialog input")
        .first()
        .get_attribute("name")
        .await
        .expect("the field read")
        .unwrap_or_default();
    assert_eq!(
        focused,
        format!("input:{first}"),
        "Pressing the field's border focused {}.",
        if focused.is_empty() {
            "nothing"
        } else {
            &focused
        }
    );
}

#[then("no field in the dialog is marked as wrong")]
async fn no_field_in_the_dialog_is_marked_as_wrong(world: &mut WebWorld) {
    for field in fields_of(world).await {
        assert!(
            !field.invalid,
            "The {} field says what is in it is wrong before anything has been typed.",
            field.name
        );
    }
}

/// A field's label as it is drawn.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelDrawn {
    text: String,
    input: Rect,
    label: Rect,
    font_size: f64,
    colour: String,
    // What is painted behind the label's words, which once it is lifted is its own background
    // rather than the dialog's.
    background: Option<String>,
    transitions: Vec<String>,
    animation: String,
}

/// A field as the page measures it, before it is known to have a label and a border.
#[derive(Deserialize)]
struct LabelFound {
    name: String,
    #[serde(rename = "box")]
    drawn: Option<Rect>,
    label: Option<LabelDrawn>,
}

/// A field's label as it is drawn, with what a reader sees as the field: the nearest thing around
/// the input that draws a border.
#[derive(Clone, Debug)]
struct LabelSeen {
    drawn: Rect,
    label: LabelDrawn,
}

// Each field's label as it is drawn. A field with no label, or with no border around it, is said
// here by name, so that it fails as a sentence about the field rather than as an error from
// inside the page.
async fn labels_of(world: &WebWorld) -> Vec<LabelSeen> {
    let seen: Vec<LabelFound> = evaluated(
        world,
        &format!(
            r#"(() => {{
    {LOOKING}
    return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {{
      const box = boxOf(input);
      const text = labelTextOf(input);
      const style = text && getComputedStyle(text);
      return {{
        name: input.name,
        box: box ? rect(box) : null,
        label: text
          ? {{
              text: text.textContent.trim(),
              input: rect(input),
              label: rect(text),
              fontSize: parseFloat(style.fontSize),
              colour: style.color,
              background: behind(text),
              transitions: style.transitionDuration.split(",").map((value) => value.trim()),
              animation: style.animationName,
            }}
          : null,
      }};
    }});
  }})()"#
        ),
    )
    .await;
    assert!(!seen.is_empty(), "The dialog has no fields.");
    seen.into_iter()
        .map(|LabelFound { name, drawn, label }| {
            let label = label.unwrap_or_else(|| panic!("The {name} field has no label."));
            let drawn = drawn.unwrap_or_else(|| panic!("The {name} field draws no border."));
            LabelSeen { drawn, label }
        })
        .collect()
}

// "the email address field" is the field whose label reads "Email address". Found by its words
// with the test locale's marks taken off, so that a field is named the same way in a scenario
// whatever language the page is in.
async fn label_of(world: &WebWorld, field: &str) -> LabelSeen {
    labels_of(world)
        .await
        .into_iter()
        .find(|seen| unmarked(&seen.label.text).to_lowercase() == field.to_lowercase())
        .unwrap_or_else(|| panic!("The dialog has no {field} field."))
}

// Found by the label a reader sees, spelled as the dialog spells it, as assistive technology
// finds a field.
async fn input_of(world: &WebWorld, field: &str) -> Locator {
    let text = label_of(world, field).await.label.text;
    world.page().locator(DIALOG).get_by_label(&text, true)
}

// Resting is lying across the middle of the line the input takes, starting no further left than
// the input does: where whatever is typed would be.
fn assert_resting(seen: &LabelSeen) {
    let LabelDrawn {
        text, input, label, ..
    } = &seen.label;
    let middle = input.top + input.height / 2.0;
    assert!(
        label.top <= middle && label.bottom >= middle,
        "The label \"{text}\" is not on the line where the field is typed in."
    );
    assert!(
        label.left >= input.left - 0.5,
        "The label \"{text}\" starts to the left of where the field is typed in."
    );
}

fn assert_between_sides(seen: &LabelSeen) {
    let LabelDrawn { text, label, .. } = &seen.label;
    assert!(
        label.left >= seen.drawn.left - 0.5 && label.right <= seen.drawn.right + 0.5,
        "The label \"{text}\" runs past a side of its field."
    );
}

#[then("every label in the dialog is between its field's sides")]
async fn every_label_in_the_dialog_is_between_its_fields_sides(world: &mut WebWorld) {
    for seen in labels_of(world).await {
        assert_between_sides(&seen);
    }
}

#[then(regex = r"^the (.+) field's label is between its field's sides$")]
async fn the_fields_label_is_between_its_fields_sides(world: &mut WebWorld, field: String) {
    assert_between_sides(&label_of(world, &field).await);
}

#[then("every field in the dialog is as tall as the submit button")]
async fn every_field_in_the_dialog_is_as_tall_as_the_submit_button(world: &mut WebWorld) {
    let pressed = box_of(world, SUBMIT).await;
    for seen in labels_of(world).await {
        assert!(
            (seen.drawn.height - pressed.height).abs() <= 1.0,
            "The {} field is {} pixels tall, and the submit button {}.",
            seen.label.text,
            seen.drawn.height.round(),
            pressed.height.round()
        );
    }
}

#[then(regex = r"^the (.+) field's label rests where its field is typed in$")]
async fn the_fields_label_rests_where_its_field_is_typed_in(world: &mut WebWorld, field: String) {
    assert_resting(&label_of(world, &field).await);
}

#[when(regex = r"^the (.+) field is focused$")]
async fn the_field_is_focused(world: &mut WebWorld, field: String) {
    input_of(world, &field)
        .await
        .focus()
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be focused: {failure}"));
}

/// The session with Chromium's developer tools that a state forced on a field lasts as long as.
struct Autofilling(
    #[expect(
        dead_code,
        reason = "held and never read: the state the session forced on the field lasts only as \
                  long as the session does, so it is kept for the rest of the scenario"
    )]
    CDPSession,
);

// The browser filling a field in, as it does with an email address and a password it has saved.
// A scenario's browser has nothing saved, so Chromium is told through its DevTools protocol to
// take the field as filled in by it: the field then matches :autofill and wears the browser's own
// tint, and, being empty, still counts as showing its placeholder; both of what a field filled in
// before anybody touched the page does. The field is marked so the protocol can find it, and the
// session is kept for the rest of the scenario, since a state it forced lasts only as long as it
// does.
#[when(regex = r"^the browser fills the (.+) field in$")]
async fn the_browser_fills_the_field_in(world: &mut WebWorld, field: String) {
    let input = format!("({})", input_by_label(&field));
    evaluated::<Value>(
        world,
        &format!(r#"{input}.setAttribute("data-spec-autofilled", "")"#),
    )
    .await;
    let session = world
        .context()
        .new_cdp_session(world.page())
        .await
        .expect("a session with Chromium's DevTools");
    let sent = |method: &'static str, params: Option<Value>| {
        let session = session.clone();
        async move {
            let answered = session
                .send(method, params)
                .await
                .unwrap_or_else(|failure| panic!("Chromium would not {method}: {failure}"));
            // Playwright's driver hands back what Chromium answered under "result", where
            // Playwright for JavaScript gives the answer itself.
            answered.get("result").cloned().unwrap_or(answered)
        }
    };
    sent("DOM.enable", None).await;
    sent("CSS.enable", None).await;
    let document = sent("DOM.getDocument", None).await;
    let root = document["root"]["nodeId"].clone();
    let found = sent(
        "DOM.querySelector",
        Some(json!({ "nodeId": root, "selector": "[data-spec-autofilled]" })),
    )
    .await;
    sent(
        "CSS.forcePseudoState",
        Some(json!({ "nodeId": found["nodeId"], "forcedPseudoClasses": ["autofill"] })),
    )
    .await;
    world.keep(Autofilling(session));
    assert!(
        evaluated::<bool>(world, &format!(r#"{input}.matches(":autofill")"#)).await,
        "The {field} field was not taken as filled in by the browser."
    );
}

// What is painted in the middle of the field, read from a picture of it rather than from its
// style: the browser's tint is laid on as a background nothing on the page can take away, so the
// field's background always says the tint, and what covers it is a shadow painted over it. The
// picture is read back through a canvas in the page, which is the one thing to hand that reads a
// PNG.
#[then(regex = r"^the (.+) field is painted the colour of the dialog$")]
async fn the_field_is_painted_the_colour_of_the_dialog(world: &mut WebWorld, field: String) {
    let bounds = input_of(world, &field)
        .await
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("The {field} field is not on the page."));
    let picture = world
        .page()
        .screenshot(
            ScreenshotOptions::builder()
                .clip(ScreenshotClip {
                    x: (bounds.x + bounds.width / 2.0).round() - 1.0,
                    y: (bounds.y + bounds.height / 2.0).round() - 1.0,
                    width: 3.0,
                    height: 3.0,
                })
                .build(),
        )
        .await
        .expect("a picture of the field");
    let source = format!("data:image/png;base64,{}", STANDARD.encode(picture));
    let painted: Option<String> = evaluated(
        world,
        &format!(
            r#"(async () => {{
      const image = new Image();
      image.src = {};
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.width;
      canvas.height = image.height;
      const drawing = canvas.getContext("2d");
      if (drawing === null) return null;
      drawing.drawImage(image, 0, 0);
      const [red, green, blue] = drawing.getImageData(1, 1, 1, 1).data;
      return "rgb(" + red + ", " + green + ", " + blue + ")";
    }})()"#,
            quoted(&source)
        ),
    )
    .await;
    let painted = painted.expect("The picture of the field could not be read.");
    assert_eq!(painted, style_of(world, CONTENT, "background-color").await);
}

#[when(regex = r"^something is typed into the (.+) field$")]
async fn something_is_typed_into_the_field(world: &mut WebWorld, field: String) {
    input_of(world, &field)
        .await
        .fill("someone@example.com", None)
        .await
        .unwrap_or_else(|failure| panic!("The {field} field could not be typed in: {failure}"));
}

#[then(regex = r"^the (.+) field's label is on the field's top edge$")]
async fn the_fields_label_is_on_the_fields_top_edge(world: &mut WebWorld, field: String) {
    let seen = label_of(world, &field).await;
    assert!(
        seen.label.label.top < seen.drawn.top && seen.label.label.bottom > seen.drawn.top,
        "The label \"{}\" does not sit across its field's top edge.",
        seen.label.text
    );
}

#[then(regex = r"^the (.+) field's label is smaller than the (.+) field's label$")]
async fn the_fields_label_is_smaller_than_the_fields_label(
    world: &mut WebWorld,
    field: String,
    other: String,
) {
    let seen = label_of(world, &field).await.label;
    let compared = label_of(world, &other).await.label;
    assert!(
        seen.font_size < compared.font_size,
        "The label \"{}\" is {} pixels, and \"{}\" {}.",
        seen.text,
        seen.font_size,
        compared.text,
        compared.font_size
    );
}

#[then(regex = r"^the (.+) field's label is not animated$")]
async fn the_fields_label_is_not_animated(world: &mut WebWorld, field: String) {
    let seen = label_of(world, &field).await.label;
    for duration in &seen.transitions {
        // As Number.parseFloat reads "0s": the number it begins with.
        let moving: f64 = duration
            .trim_end_matches(|each: char| each.is_ascii_alphabetic())
            .parse()
            .unwrap_or(f64::NAN);
        assert!(
            moving == 0.0,
            "The label \"{}\" moves over {duration}.",
            seen.text
        );
    }
    assert_eq!(
        seen.animation, "none",
        "The label \"{}\" runs the animation {}.",
        seen.text, seen.animation
    );
}

#[then(
    regex = r"^the (.+) field's label reads against what is behind it at no less than ([\d.]+) to 1$"
)]
async fn the_fields_label_reads_against_what_is_behind_it_at_no_less_than(
    world: &mut WebWorld,
    field: String,
    least: String,
) {
    let seen = label_of(world, &field).await.label;
    let background = seen
        .background
        .as_deref()
        .unwrap_or_else(|| panic!("Nothing behind the label \"{}\".", seen.text));
    let ratio = contrast(&seen.colour, background);
    let wanted: f64 = least
        .parse()
        .unwrap_or_else(|_| panic!("{least} is not a number."));
    assert!(
        ratio >= wanted,
        "The label \"{}\" reads at {ratio:.2} to 1, and wanted {least}.",
        seen.text
    );
}

// What a reader types, and what a field then holds and says --------------------------------------

/// The input a reader knows by `field`, found in the page by its label's words as the page spells
/// them, for steps that ask the page about it directly.
fn input_by_label(field: &str) -> String {
    format!(
        r#"
  [...document.querySelectorAll("section.dialog input")].find(
    (input) => [...(input.labels?.[0]?.children ?? [])]
      .some((child) => !child.contains(input) && child.textContent.split({}).join("").split({}).join("").trim().toLowerCase() === {}),
  )"#,
        quoted(OPENS),
        quoted(CLOSES),
        quoted(&field.to_lowercase())
    )
}

// A box to tick ------------------------------------------------------------------------------------

fn terms_box(world: &WebWorld) -> Locator {
    world.page().locator(format!(
        r#"{DIALOG} input[type="checkbox"][name="termsOfUse"]"#
    ))
}

// Its own words, found as the box's label rather than by what they say, so that words drawn
// beside it and not tied to it do not count. Pressed where the link in them is not, since a link
// pressed goes where it leads.
fn words_of(world: &WebWorld) -> Locator {
    world
        .page()
        .locator(format!(r#"{DIALOG} label[for="field-termsOfUse"]"#))
}

#[then("the terms of use box has its words to its right")]
async fn the_terms_of_use_box_has_its_words_to_its_right(world: &mut WebWorld) {
    let drawn = terms_box(world)
        .bounding_box()
        .await
        .expect("the box measured");
    let words = words_of(world)
        .bounding_box()
        .await
        .expect("the words measured");
    let (Some(drawn), Some(words)) = (drawn, words) else {
        panic!("There is no box, or no words.");
    };
    assert!(
        words.x >= drawn.x + drawn.width,
        "The words do not begin to the right of the box."
    );
    assert!(
        words.y < drawn.y + drawn.height && drawn.y < words.y + words.height,
        "The words are not beside the box."
    );
}

#[when("the words beside the terms of use box are pressed")]
async fn the_words_beside_the_terms_of_use_box_are_pressed(world: &mut WebWorld) {
    words_of(world)
        .click(
            ClickOptions::builder()
                .position(Position { x: 2.0, y: 2.0 })
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The words could not be pressed: {failure}"));
}

#[then("the terms of use box is ticked")]
async fn the_terms_of_use_box_is_ticked(world: &mut WebWorld) {
    assert!(
        terms_box(world).is_checked().await.expect("the box read"),
        "The box is not ticked."
    );
}
