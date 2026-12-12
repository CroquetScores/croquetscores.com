//! Reading a page for the test locale's marks (`languages.rs`), as
//! `specs/web-units/support/marks.ts` reads one. Here rather than with `language.feature`'s steps,
//! whose rules first needed them, because every page whose words are held to the reader's language
//! reads them the same way, and one reader of them is one answer.
use crate::browser::Browsing;
use crate::scenario_languages::{CLOSES, OPENS};

/// Whether `text` is marked at both ends, as a phrase from a catalogue is.
pub fn is_marked(text: &str) -> bool {
    text.starts_with(OPENS) && text.ends_with(CLOSES)
}

/// Every piece of text a reader sees within the selector, each of which must be marked at both
/// ends: one that is not came from somewhere other than a catalogue. What the reader typed is in
/// the fields rather than in the text, and is not looked at.
///
/// The TypeScript reader leaves out whatever matches the names it is given, since a name, such as
/// the site's own, is not a word of anybody's language. Nothing read here yet has a name in it, so
/// that comes with the first feature that reads one.
const TEXTS_WITHIN: &str = r#"(selector) => {
  const root = document.querySelector(selector);
  if (!root) return null;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const texts = [];
  // The text read last, and where it was kept among the texts, if it was.
  let last = null;
  let lastAt = -1;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    // A script is code and not words, whatever it says to the browser.
    if (node.parentNode && node.parentNode.nodeName === "SCRIPT") continue;
    const text = node.textContent.trim();
    // A phrase laid out over more than one line, its words parted by line breaks rather than
    // spaces, is still one phrase, read as it is said.
    const before = node.previousSibling;
    if (before?.nodeName === "BR" && before.previousSibling === last && lastAt >= 0) {
      texts[lastAt] += " " + text;
      last = node;
      continue;
    }
    last = node;
    lastAt = -1;
    // Text with no letter in it, such as the arrows Up and Down are drawn as, is no word of any
    // language.
    if (/\p{L}/u.test(text)) lastAt = texts.push(text) - 1;
  }
  return texts;
}"#;

/// The text within `selector` that did not come from a catalogue.
///
/// # Panics
///
/// Where nothing on the page matches `selector`, where there are no words within it, or where the
/// page cannot be asked, as `Browsing::evaluate` says.
pub async fn unmarked_within(browsing: &Browsing, selector: &str) -> Vec<String> {
    let found: Option<Vec<String>> = browsing.evaluate(TEXTS_WITHIN, &selector).await;
    let found =
        found.unwrap_or_else(|| panic!("There is nothing on the page matching {selector}."));
    assert!(!found.is_empty(), "There are no words in {selector}.");

    // A phrase still holding a place for something is a stray too, though it is marked at both
    // ends like any other: what a reader sees is {siteName}, which is nobody's language, and the
    // marks would otherwise say it came from a catalogue and leave it at that.
    let left_to_fill = regex::Regex::new(r"\{[A-Za-z]+\}").expect("a pattern");
    found
        .into_iter()
        .filter(|text| left_to_fill.is_match(text) || !is_marked(text))
        .collect()
}
