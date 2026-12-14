//! How a button on a page is drawn, set against the style every button but the submit button is
//! drawn in (STYLE.md section 5b). Here rather than beside one feature, because more than one page
//! says something is drawn that way. The TypeScript harness's was `specs/web/support/buttons.ts`.
//!
//! The style is read from a plain button made for the purpose in the dialog's own row of buttons,
//! and taken away again, rather than from a button already on the page: a dialog need not have
//! one, and the rule is about the style rather than about any one button drawn in it. Everything
//! is read from what the browser drew rather than from the classes, so that a rule written for
//! one and not the other shows.
use std::collections::HashMap;

use serde::Deserialize;
use serde_json::json;

use super::evaluate_with::evaluate_with;
use super::world::WebWorld;

const DRAWN: [&str; 10] = [
    "background-color",
    "color",
    "border-top-width",
    "border-top-style",
    "border-top-color",
    "border-radius",
    "font-family",
    "font-size",
    "font-weight",
    "min-height",
];

/// How an element was drawn, and a button beside it.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsDrawn {
    /// How the element asked about was drawn.
    pub it: HashMap<String, String>,
    /// How a button other than the submit button is drawn beside it.
    pub a_button: HashMap<String, String>,
}

/// How `selector` is drawn, and how a button other than the submit button is drawn in the same
/// dialog; nothing where either is not on the page.
///
/// # Panics
///
/// Where the page cannot be asked.
pub async fn drawn_beside_a_button(world: &WebWorld, selector: &str) -> Option<AsDrawn> {
    evaluate_with(
        world.page(),
        r##"({ selector, drawn }) => {
          const it = document.querySelector(selector);
          const row = document.querySelector("section.dialog .dialog-buttons");
          if (!it || !row) return null;
          const probe = document.createElement("a");
          probe.className = "button";
          probe.href = "#";
          probe.textContent = "A button";
          row.prepend(probe);
          const read = (element) => {
            const style = getComputedStyle(element);
            return Object.fromEntries(
              drawn.map((name) => [name, style.getPropertyValue(name)]),
            );
          };
          const found = { it: read(it), aButton: read(probe) };
          probe.remove();
          return found;
        }"##,
        &json!({ "selector": selector, "drawn": DRAWN }),
    )
    .await
}
