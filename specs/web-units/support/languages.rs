//! The languages the scenarios in a browser offer: English, with the example form's words and the
//! example range's and passphrase's rules added, and a test locale made from that
//! (`specs/web-units/support/languages.ts`).
//!
//! The test locale is English with every phrase marked where it begins and ends. It is made from
//! the English catalogue rather than written by hand, so a word with no English entry cannot be in
//! it either; a word on a page in the test locale that is not marked came from somewhere other than
//! a catalogue. It exists only here. Nobody else is offered it.
//!
//! The TypeScript locale marks a value that is markup, an email's body, inside its tags rather
//! than around them. Nothing a browser is shown here is an email yet, so that comes with the first
//! feature that shows one.
use std::sync::LazyLock;

use croquetscores_web::language::Language;
use croquetscores_web::languages::english::ENGLISH;

/// The tag the test locale goes by.
pub const TEST_LOCALE_TAG: &str = "en-XA";

/// How the test locale marks the beginning and the end of every phrase.
pub const OPENS: &str = "⟦";
/// How the test locale marks the end of every phrase.
pub const CLOSES: &str = "⟧";

/// `text` with the test locale's marks taken off, where it has them.
pub fn unmarked(text: &str) -> String {
    text.replace(OPENS, "").replace(CLOSES, "")
}

/// English, with the example form's words and the example range's and passphrase's rules added.
pub static ENGLISH_FOR_SCENARIOS: LazyLock<Language> = LazyLock::new(|| {
    let mut english = ENGLISH.clone();
    english.words.extend(
        [
            ("example.title", "Example"),
            ("example.start", "Start"),
            ("example.end", "End"),
            ("example.step", "Step"),
            ("example.passphrase", "Passphrase"),
            ("example.submit", "Send"),
            ("example.notice", "This is an example notice."),
            ("example.refused", "This is an example refusal."),
            ("Range.StartMissing", "Enter a start."),
            ("Range.StartNegative", "The start cannot be below zero."),
            ("Range.EndMissing", "Enter an end."),
            (
                "Range.StepNotPositive",
                "The step has to be more than zero.",
            ),
            (
                "Range.StepNotRound",
                "The step has to be a multiple of five.",
            ),
            (
                "Range.EndBeforeStart",
                "The end cannot come before the start.",
            ),
            ("Passphrase.Missing", "Enter a passphrase."),
            (
                "Passphrase.TooShort",
                "The passphrase has to be at least 12 characters.",
            ),
        ]
        .map(|(key, said)| (key.to_owned(), said.to_owned())),
    );
    english
});

fn marked(text: &str) -> String {
    format!("{OPENS}{text}{CLOSES}")
}

/// English for the scenarios with every phrase marked where it begins and ends.
pub static TEST_LOCALE: LazyLock<Language> = LazyLock::new(|| Language {
    tag: TEST_LOCALE_TAG,
    // Leaked, once, since a language's name is a name for as long as the site runs.
    name: Box::leak(marked(ENGLISH_FOR_SCENARIOS.name).into_boxed_str()),
    direction: ENGLISH_FOR_SCENARIOS.direction,
    words: ENGLISH_FOR_SCENARIOS
        .words
        .iter()
        .map(|(key, said)| (key.clone(), marked(said)))
        .collect(),
});

/// The languages the scenarios' site offers, English first, which is the one it falls back to.
pub fn scenario_languages() -> Vec<Language> {
    vec![ENGLISH_FOR_SCENARIOS.clone(), TEST_LOCALE.clone()]
}
