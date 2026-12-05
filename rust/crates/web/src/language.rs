//! Every word a page shows comes from a catalogue for the reader's language, looked up by what
//! the word is for, so that a page can be put into another language by adding a catalogue and
//! by nothing else.
//!
//! Only what a catalogue is made of is here yet. Which language a reader is answered in, and
//! the saying of a word with what fills it in, come with the features that hold them.
use std::collections::HashMap;

/// Words for one language, by what each is for. `{name}` is filled in when said.
pub type Words = HashMap<String, String>;

/// Which way a language is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    LeftToRight,
    RightToLeft,
}

#[derive(Debug, Clone)]
pub struct Language {
    /// Its tag, as a page's lang attribute and a browser's Accept-Language say it.
    pub tag: &'static str,
    /// Its name, written in itself, which is how a reader looks for it.
    pub name: &'static str,
    pub direction: Direction,
    pub words: Words,
}

/// The words of a catalogue from its entries, each being what the words are for and then the
/// words.
///
/// # Panics
///
/// Where two entries are for the same thing, since one of them would otherwise be lost without
/// a word said. The TypeScript catalogues refuse a key written twice by hand, being object
/// literals, but not one written by hand that a name taken from the domain then overwrites;
/// here neither is let through, and every language's feature reads its catalogue, so a
/// catalogue with one fails there before a page could.
pub fn words<K: Into<String>, V: Into<String>>(entries: impl IntoIterator<Item = (K, V)>) -> Words {
    let mut words = Words::new();
    for (key, said) in entries {
        let key = key.into();
        assert!(
            !words.contains_key(&key),
            "The catalogue has two entries for {key}."
        );
        words.insert(key, said.into());
    }
    words
}
