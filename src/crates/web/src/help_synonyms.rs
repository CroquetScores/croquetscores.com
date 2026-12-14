//! The words readers ask with that the help does not use, and what a question is made into before
//! it is searched for (`help_synonyms.feature`).
//!
//! A question is cut into words, each word is put beside the words that mean the same in the help,
//! and the lot is searched for as alternatives and ranked by how many of them a page has.
//! Alternatives and not all-of: a question is written in sentences ("How do I make my tournament
//! visible?") whose small words no page has all of, and a search that wanted every one would
//! answer almost nothing.

use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

use crate::languages::help_synonyms::{
    afrikaans::AFRIKAANS, czech::CZECH, egyptian::EGYPTIAN, english::ENGLISH, german::GERMAN,
    greek::GREEK, latvian::LATVIAN, norwegian::NORWEGIAN, portuguese::PORTUGUESE, spanish::SPANISH,
    swedish::SWEDISH, welsh::WELSH,
};

/// Pairs of words that mean the same here, each written once and read both ways. A pair is not
/// carried further: "live" for "publish" and "visible" for "publish" do not make "live" and
/// "visible" the same, because they are not, and a chain of such steps ends at words that have
/// nothing to do with the first.
pub type HelpSynonyms = [(&'static str, &'static str)];

/// A question as it is searched for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedQuestion {
    /// Every word searched for, what was typed first and then what means the same.
    pub words: Vec<String>,
    /// The words as Postgres is asked for them, or nothing where there are none.
    pub query: String,
}

/// The synonyms kept for the language with `tag`; none at all if it is not one. By the tag the
/// site knows each language by, as the rules a language is searched by are
/// (`help_search_configurations.rs`).
#[must_use]
pub fn help_synonyms_of(tag: &str) -> Option<&'static HelpSynonyms> {
    match tag {
        "en" => Some(ENGLISH),
        "de" => Some(GERMAN),
        "es" => Some(SPANISH),
        "sv" => Some(SWEDISH),
        "nb" => Some(NORWEGIAN),
        "pt" => Some(PORTUGUESE),
        "el" => Some(GREEK),
        "ar-EG" => Some(EGYPTIAN),
        "af" => Some(AFRIKAANS),
        "cs" => Some(CZECH),
        "lv" => Some(LATVIAN),
        "cy" => Some(WELSH),
        _ => None,
    }
}

// A word is a run of letters, marks or digits in any script. Everything else, which includes
// every symbol Postgres reads as part of a query, is a gap between words and so can never reach
// the query. Marks are part of a word: in some scripts they are the vowels.
fn is_part_of_a_word(character: char) -> bool {
    matches!(
        character.general_category_group(),
        GeneralCategoryGroup::Letter | GeneralCategoryGroup::Mark | GeneralCategoryGroup::Number
    )
}

// Composed first, so that a letter typed with its mark beside it is the letter the page has.
fn words_in(text: &str) -> Vec<String> {
    let composed = text.nfc().collect::<String>().to_lowercase();
    composed
        .split(|character: char| !is_part_of_a_word(character))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

// Each word once, in the order first found: the set says what has been found, which takes the
// same time however long the question, and the list keeps the order, which a set would not.
fn add(words: &mut Vec<String>, found: &mut HashSet<String>, word: String) {
    if found.insert(word.clone()) {
        words.push(word);
    }
}

/// `question` and what in it means the same, ready to be searched for.
#[must_use]
pub fn expand_question(question: &str, synonyms: &[(&str, &str)]) -> ExpandedQuestion {
    let mut words = Vec::new();
    let mut found = HashSet::new();
    for typed in words_in(question) {
        add(&mut words, &mut found, typed.clone());
        for &(first, second) in synonyms {
            // Held to the same words a question is, since a synonym is written by hand and one
            // with a hyphen or a quotation mark in it would otherwise reach the query as it
            // stands and break every search in its language.
            let other = if first == typed {
                second
            } else if second == typed {
                first
            } else {
                continue;
            };
            for word in words_in(other) {
                add(&mut words, &mut found, word);
            }
        }
    }
    // Each in quotes so that a word is a word whatever it is, and joined by "or" so that a page
    // need have only some of them.
    let query = words
        .iter()
        .map(|word| format!("'{word}'"))
        .collect::<Vec<_>>()
        .join(" | ");
    ExpandedQuestion { words, query }
}
