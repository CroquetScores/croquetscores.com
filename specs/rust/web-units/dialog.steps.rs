//! The steps of `dialog.feature`, carried out in a browser against `rust/crates/web/src/dialog.rs`,
//! by way of the example form `form.feature` is carried out against, served on a socket of its own.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
//!
//! The files of the support are included under names no steps beneath the web tier say of their
//! own, since the check that nothing beneath names the web tier (`layers.feature`) counts every
//! module a runner of the web tier's has as the web tier's, wherever its file is.
#![warn(clippy::pedantic)]
#[path = "support/browser.rs"]
#[allow(dead_code)]
mod browser;
#[path = "support/dialog_fields.rs"]
#[allow(dead_code)]
mod dialog_fields;
#[path = "support/example_failures.rs"]
mod example_failures;
#[path = "support/example_form.rs"]
#[allow(dead_code)]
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

use browser::Browsing;
use cucumber::{World as _, then};
use example_form::example_site;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Rect {
    top: f64,
    bottom: f64,
    height: f64,
}

#[derive(Debug, Deserialize)]
struct MessageSeen {
    text: String,
    rect: Rect,
    weight: String,
    colour: String,
    background: Option<String>,
}

/// A field that has a message, as it is drawn.
#[derive(Debug, Deserialize)]
struct FieldSeen {
    name: String,
    /// What a reader sees as the field: the nearest thing around the input that draws a border.
    #[serde(rename = "box")]
    drawn: Option<Rect>,
    message: MessageSeen,
}

/// Found by what is drawn rather than by class names, and never a hidden input, which is not a
/// field a reader sees or types into, so that a field drawn some other way fails however tidy the
/// markup around it looks. What is painted behind a message is its own background, or, where it
/// has none, that of the first thing around it that has one.
const MESSAGES: &str = r#"() => {
  const rect = (element) => {
    const r = element.getBoundingClientRect();
    return { top: r.top, bottom: r.bottom, height: r.height };
  };
  const boxOf = (input) => {
    let box = input;
    while (box && parseFloat(getComputedStyle(box).borderTopWidth) === 0) box = box.parentElement;
    return box;
  };
  const behind = (element) => {
    let back = element;
    while (back && ["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle(back).backgroundColor)) back = back.parentElement;
    return back ? getComputedStyle(back).backgroundColor : null;
  };
  return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].flatMap((input) => {
    const field = input.closest(".field");
    const message = field && field.querySelector(".field-message");
    if (!message) return [];
    const box = boxOf(input);
    return [{
      name: input.name,
      box: box ? rect(box) : null,
      message: {
        text: message.textContent.trim(),
        rect: rect(message),
        weight: getComputedStyle(message).fontWeight,
        colour: getComputedStyle(message).color,
        background: behind(message),
      },
    }];
  });
}"#;

/// The fields that have a message, which a form shows only where something needs attention. A
/// dialog showing none has nothing for these steps to judge, and says so rather than passing over
/// an empty list.
///
/// # Panics
///
/// Where no field in the dialog has a message, or the page cannot be asked.
async fn messages_of(browsing: &Browsing) -> Vec<FieldSeen> {
    let shown: Vec<FieldSeen> = browsing.evaluate(MESSAGES, &()).await;
    assert!(!shown.is_empty(), "No field in the dialog has a message.");
    shown
}

/// Checks that every message in the dialog says something, is shown, and sits beneath the border
/// of its field.
///
/// # Panics
///
/// Where a message says nothing, or is not shown, or its field draws no border, or it is not
/// beneath the field, or no field has a message, or the page cannot be asked.
#[then("every message in the dialog sits beneath its field")]
async fn every_message_sits_beneath_its_field(browsing: &mut Browsing) {
    for field in messages_of(browsing).await {
        let name = &field.name;
        assert!(
            !field.message.text.is_empty(),
            "The {name} field's message says nothing."
        );
        assert!(
            field.message.rect.height > 0.0,
            "The {name} field's message is not shown."
        );
        let drawn = field
            .drawn
            .unwrap_or_else(|| panic!("The {name} field draws no border."));
        assert!(
            field.message.rect.top >= drawn.bottom - 0.5,
            "The {name} field's message is not beneath the field."
        );
    }
}

/// Checks that every message in the dialog is drawn bold.
///
/// # Panics
///
/// Where a message's weight is not a number, or is less than bold, or no field has a message, or
/// the page cannot be asked.
#[then("every message in the dialog is bold")]
async fn every_message_is_bold(browsing: &mut Browsing) {
    for field in messages_of(browsing).await {
        let weight: f64 = field.message.weight.parse().unwrap_or_else(|_| {
            panic!(
                "The {} field's message has a weight of {}.",
                field.name, field.message.weight
            )
        });
        assert!(
            weight >= 700.0,
            "The {} field's message has a weight of {weight}.",
            field.name
        );
    }
}

/// The numbers in a colour as the browser computes it, red, green and blue first.
///
/// # Panics
///
/// Where a part of `colour` made of digits and points is not a number, which no colour the browser
/// computes has.
fn channels(colour: &str) -> Vec<f64> {
    colour
        .split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().expect("a number"))
        .collect()
}

/// Red is the red channel well ahead of both others, whichever theme's red it is.
///
/// # Panics
///
/// Where a message is not red, or no field has a message, or the page cannot be asked.
#[then("every message in the dialog is red")]
async fn every_message_is_red(browsing: &mut Browsing) {
    for field in messages_of(browsing).await {
        let colour = &field.message.colour;
        let numbers = channels(colour);
        let [red, green, blue] = [0, 1, 2].map(|at| numbers.get(at).copied().unwrap_or(0.0));
        assert!(
            red >= 150.0 && red >= green * 1.5 && red >= blue * 1.5,
            "The {} field's message is {colour}, which is not red.",
            field.name
        );
    }
}

/// WCAG 2.1 relative luminance, from a computed colour.
///
/// # Panics
///
/// Where `colour` does not have three numbers.
fn luminance(colour: &str) -> f64 {
    let numbers = channels(colour);
    assert!(
        numbers.len() >= 3,
        "{colour} is not a colour this can read."
    );
    let [red, green, blue] = [0, 1, 2].map(|at| {
        let channel = numbers[at] / 255.0;
        if channel <= 0.039_28 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    0.0722f64.mul_add(blue, 0.2126f64.mul_add(red, 0.7152 * green))
}

/// WCAG 2.1 contrast ratio between two computed colours.
///
/// # Panics
///
/// As `luminance` does: where either colour does not have three numbers.
fn contrast(first: &str, second: &str) -> f64 {
    let (one, two) = (luminance(first), luminance(second));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

/// Checks the contrast of every message in the dialog against what is painted behind it.
///
/// # Panics
///
/// Where a message reads at less than `least` to 1, or nothing is painted behind it, or its colour
/// or what is behind it cannot be read, or no field has a message, or the page cannot be asked.
#[then(expr = "every message in the dialog reads against its content at no less than {float} to 1")]
async fn every_message_reads_against_its_content(browsing: &mut Browsing, least: f64) {
    for field in messages_of(browsing).await {
        let name = &field.name;
        let background = field
            .message
            .background
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing behind the {name} field's message."));
        let ratio = contrast(&field.message.colour, background);
        assert!(
            ratio >= least,
            "The {name} field's message reads at {ratio:.2} to 1, and wanted {least}."
        );
    }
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
            "/../../../specs/rust/web-units/dialog.feature"
        ))
        .await;
    browser::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
