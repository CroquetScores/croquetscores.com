//! The language the specs use to find words that did not come from a catalogue: English with
//! every phrase marked where it begins and ends, as `testLocale.ts` is for the TypeScript site. A
//! word on a page in it that is not marked came from somewhere other than a catalogue.
//!
//! Made from the English catalogue rather than written by hand, so a word with no English entry
//! cannot be in it either. A site offers it only when it has the test control (`test_control.rs`),
//! which the site as a command decides (src/bin/site.rs); nobody else is offered it.

use std::fmt::Write as _;
use std::sync::LazyLock;

use crate::language::{Language, words};
use crate::languages::english::ENGLISH;

/// Its tag, which no browser asks for unless it is a scenario's.
pub const TEST_LOCALE_TAG: &str = "en-XA";

/// How the test locale marks the beginning of every phrase.
pub const OPENS: &str = "⟦";
/// How the test locale marks the end of every phrase.
pub const CLOSES: &str = "⟧";

// A language's name is held for as long as the site runs, as a catalogue's own is written into
// the program, so the marked one is made once and kept here.
static NAME: LazyLock<String> = LazyLock::new(|| marked(ENGLISH.name));

/// The test locale, made from English.
pub static TEST_LOCALE: LazyLock<Language> = LazyLock::new(|| Language {
    tag: TEST_LOCALE_TAG,
    name: NAME.as_str(),
    direction: ENGLISH.direction,
    words: words(
        ENGLISH
            .words
            .iter()
            .map(|(key, said)| (key.clone(), marked(said))),
    ),
});

/// `languages`, the site's own, with the test locale after them where the site has the test
/// control, and as they are where it has not. Decided here rather than where the site is put
/// together, so that a scenario of the control holds the site to the same choice
/// (`test_control.feature`).
#[must_use]
pub fn offered_with(mut languages: Vec<Language>, test_control: bool) -> Vec<Language> {
    if test_control {
        languages.push(TEST_LOCALE.clone());
    }
    languages
}

/// `text` marked as the test locale marks it. A value the site holds as markup, an email's body
/// and nothing else, is marked inside its tags rather than around them. What a reader sees is
/// then marked, as it is on a page, while the markup stays markup: marking the whole value would
/// put the marks outside the paragraphs, where no reader sees them, and leave every paragraph
/// looking as though it came from somewhere other than a catalogue.
#[must_use]
pub fn marked(text: &str) -> String {
    if text.contains('<') {
        marked_between_tags(text)
    } else {
        format!("{OPENS}{text}{CLOSES}")
    }
}

// The words between the end of one tag and the start of the next, marked, with the whitespace
// either side of them kept out of the marks and put back around them, so that a paragraph's
// indenting stays where it was. Words before the first tag or after the last are in no tag and
// are left as they are, as the TypeScript site's pattern leaves them.
fn marked_between_tags(markup: &str) -> String {
    let mut written = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(closed) = rest.find('>') {
        let after = &rest[closed + 1..];
        let Some(opened) = after.find('<') else {
            break;
        };
        let between = &after[..opened];
        let words = between.trim();
        written.push_str(&rest[..=closed]);
        if words.is_empty() {
            written.push_str(between);
        } else {
            let before = &between[..between.len() - between.trim_start().len()];
            let behind = &between[between.trim_end().len()..];
            let _ = write!(written, "{before}{OPENS}{words}{CLOSES}{behind}");
        }
        written.push('<');
        rest = &after[opened + 1..];
    }
    written.push_str(rest);
    written
}
