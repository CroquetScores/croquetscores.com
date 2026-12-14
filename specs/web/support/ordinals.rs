//! Where a step's "first", "second" and so on counts from. The TypeScript harness's was
//! `specs/web/support/ordinals.ts`.

const WORDS: [&str; 12] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
    "eleventh", "twelfth",
];

/// Where a step's "first", "second" and so on counts from zero.
///
/// # Panics
///
/// Where the word is not here, since an index that read nothing would fail as though the thing
/// asked about were missing.
pub fn ordinal(word: &str) -> usize {
    WORDS
        .iter()
        .position(|each| *each == word)
        .unwrap_or_else(|| panic!("There is no place called {word}."))
}
