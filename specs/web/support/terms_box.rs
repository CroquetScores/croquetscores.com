//! The box on the forms that ask a reader to agree to the terms for those who write: ticked as a
//! reader ticks it, and asked of what it is labelled and where its link leads. The TypeScript
//! harness's was `specs/web/support/termsBox.ts`.
use cucumber::{given, then, when};
use serde::Deserialize;

use super::evaluate_with::evaluate_with;
use super::world::WebWorld;

const BOX: &str = r#"section.dialog input[type="checkbox"][name="termsOfUse"]"#;

// Said as a Given by the features and defined as a When by the TypeScript harness, so it is
// given both.
#[given("the terms of use are agreed to")]
#[when("the terms of use are agreed to")]
async fn the_terms_of_use_are_agreed_to(world: &mut WebWorld) {
    world
        .page()
        .locator(BOX)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The terms of use could not be agreed to: {failure}"));
}

/// What the box is labelled, and where the label's link leads.
#[derive(Debug, Deserialize)]
struct Labelled {
    label: String,
    href: Option<String>,
}

// Asked of the box by what it is labelled and where its link leads, so that a box with no words
// beside it, or words leading nowhere, does not count.
#[then("the dialog asks the reader to agree to the terms of use for those who write")]
async fn the_dialog_asks_the_reader_to_agree_to_the_terms_of_use_for_those_who_write(
    world: &mut WebWorld,
) {
    let found: Option<Labelled> = evaluate_with(
        world.page(),
        r#"(selector) => {
          const box = document.querySelector(selector);
          const label = box?.labels?.[0];
          if (!label) return null;
          return {
            label: label.textContent.trim(),
            href: label.querySelector("a")?.getAttribute("href") ?? null,
          };
        }"#,
        &BOX,
    )
    .await;
    let found = found.expect("The dialog has no box to agree with.");
    assert_eq!(found.label, "I agree to the terms of use");
    assert_eq!(found.href.as_deref(), Some("/admin/terms-of-use"));
}

// Beneath the box, found by what the box announces, as a field's message is.
#[then(expr = "the terms of use box says {string}")]
async fn the_terms_of_use_box_says(world: &mut WebWorld, words: String) {
    let said: Option<String> = evaluate_with(
        world.page(),
        r"(selector) => {
          const box = document.querySelector(selector);
          const id = box?.getAttribute('aria-describedby');
          const message = id ? document.getElementById(id) : null;
          return message ? message.textContent.trim() : null;
        }",
        &BOX,
    )
    .await;
    assert_eq!(said.as_deref(), Some(words.as_str()));
}
