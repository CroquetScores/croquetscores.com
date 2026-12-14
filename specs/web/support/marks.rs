//! Reading a page for the test locale's marks (languages.rs). Here rather than in the steps of
//! `language.feature`, whose rules first needed them, because every page whose words are held to
//! the reader's language reads them the same way, the admin's among them, and one reader of them
//! is one answer. The TypeScript harness's was `specs/web/support/marks.ts`.
use std::sync::LazyLock;

use regex::Regex;
use serde_json::json;

use super::evaluate_with::evaluate_with;
use super::languages::{CLOSES, OPENS};
use super::world::WebWorld;

static A_PLACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{[A-Za-z]+\}").expect("the pattern"));

// A phrase still holding a place for something is a stray too, though it is marked at both ends
// like any other: what a reader sees is {siteName}, which is nobody's language, and the marks
// would otherwise say it came from a catalogue and leave it at that.
/// Whether `text` still holds a place for something, as {owner}.
pub fn left_to_fill(text: &str) -> bool {
    A_PLACE.is_match(text)
}

/// Whether `text` is marked at both ends, as a phrase from a catalogue is.
pub fn is_marked(text: &str) -> bool {
    text.starts_with(OPENS) && text.ends_with(CLOSES)
}

// Every piece of text a reader sees within the selector, read as the TypeScript harness reads
// it. What the reader typed is in the fields rather than in the text, and is not looked at.
const TEXTS_WITHIN: &str = r#"({ selector, names }) => {
    const root = document.querySelector(selector);
    if (!root) return null;
    const named = [...root.querySelectorAll(names)];
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const texts = [];
    // The text read last, and where it was kept among the texts, if it was.
    let last = null;
    let lastAt = -1;
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (named.some((one) => one.contains(node))) continue;
      // A script is code and not words, whatever it says to the browser.
      if (node.parentNode && node.parentNode.nodeName === "SCRIPT") continue;
      const text = node.textContent.trim();
      // A phrase laid out over more than one line, its words parted by line
      // breaks rather than spaces, is still one phrase, read as it is said.
      const before = node.previousSibling;
      if (before?.nodeName === "BR" && before.previousSibling === last && lastAt >= 0) {
        texts[lastAt] += " " + text;
        last = node;
        continue;
      }
      last = node;
      lastAt = -1;
      // Text with no letter in it, such as the arrows Up and Down are drawn
      // as, is no word of any language.
      if (/\p{L}/u.test(text)) lastAt = texts.push(text) - 1;
    }
    return texts;
  }"#;

// Each piece of text within `selector` must be marked at both ends: one that is not came from
// somewhere other than a catalogue.
//
// Anything matching `names` is left out, because a name is not a word of anybody's language and
// so is in no catalogue to be marked: the site's own name, and each language in the list, which
// is named in its own language.
/// The text within `selector` that did not come from a catalogue.
///
/// # Panics
///
/// Where nothing on the page matches `selector`, or it has no words in it.
pub async fn unmarked_within(world: &WebWorld, selector: &str, names: &[&str]) -> Vec<String> {
    let names = if names.is_empty() {
        "nothing-at-all".to_owned()
    } else {
        names.join(", ")
    };
    let found: Option<Vec<String>> = evaluate_with(
        world.page(),
        TEXTS_WITHIN,
        &json!({ "selector": selector, "names": names }),
    )
    .await;
    let found =
        found.unwrap_or_else(|| panic!("There is nothing on the page matching {selector}."));
    assert!(!found.is_empty(), "There are no words in {selector}.");

    found
        .into_iter()
        .filter(|text| left_to_fill(text) || !is_marked(text))
        .collect()
}

/// Nothing wrong where `stray`, what [`unmarked_within`] found in `what`, is empty, and otherwise
/// what it holds as what a check found wrong.
///
/// # Errors
///
/// Where any words in `what` came from somewhere other than a catalogue.
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub fn none_stray(stray: &[String], what: &str) -> Result<(), String> {
    if stray.is_empty() {
        Ok(())
    } else {
        Err(format!("Words in {what} came from elsewhere: {stray:?}"))
    }
}

// What a reader who cannot see something hears it announced as, which is an attribute rather
// than anything on the page.
/// The name `selector` is announced by, or nothing where it has none.
///
/// # Panics
///
/// Where the page cannot be asked.
pub async fn announced_as(world: &WebWorld, selector: &str) -> Option<String> {
    evaluate_with(
        world.page(),
        r"(selector) => {
          const found = document.querySelector(selector);
          return found ? found.getAttribute('aria-label') : null;
        }",
        &selector,
    )
    .await
}
