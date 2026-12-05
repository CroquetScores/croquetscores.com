//! Every word a page shows comes from a catalogue for the reader's language, looked up by what
//! the word is for, so that a page can be put into another language by adding a catalogue and
//! by nothing else.
//!
//! What a catalogue is made of is here, and the saying of a word in a language with what fills
//! it in, which an email is written with (email_writer.rs). Which language a reader is answered
//! in, which is read from a request, comes with the features that hold it, once there is a
//! framework to read a request with.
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

/// The `dir` attribute for a page in `language`, with its leading space, or nothing.
#[must_use]
pub fn direction_attribute(language: &Language) -> &'static str {
    match language.direction {
        Direction::LeftToRight => "",
        Direction::RightToLeft => r#" dir="rtl""#,
    }
}

/// The `dir` attribute for the name of `language` where it is set among the names of others,
/// with its leading space. Said whichever way it is written, unlike a page's, since a name is set
/// in a list whose own direction is the page's, and may be the other.
#[must_use]
pub fn name_direction_attribute(language: &Language) -> &'static str {
    match language.direction {
        Direction::LeftToRight => r#" dir="ltr""#,
        Direction::RightToLeft => r#" dir="rtl""#,
    }
}

/// What it takes to say things in a language: the language, and every language the site offers,
/// the first being the one it falls back to.
#[derive(Debug, Clone, Copy)]
pub struct Speaking<'a> {
    pub language: &'a Language,
    pub offered: &'a [Language],
}

/// Speaking in `language`, falling back to the first of `offered` for a word it has not got.
#[must_use]
pub fn speaking_in<'a>(language: &'a Language, offered: &'a [Language]) -> Speaking<'a> {
    Speaking { language, offered }
}

impl Speaking<'_> {
    fn words_for(&self, key: &str) -> Option<&str> {
        self.language
            .words
            .get(key)
            .or_else(|| self.offered.first()?.words.get(key))
            .map(String::as_str)
    }

    /// Whether there are words for `key`, for what a page may or may not have.
    #[must_use]
    pub fn knows(&self, key: &str) -> bool {
        self.words_for(key).is_some()
    }

    /// The words for `key`, with each `{name}` in them filled from `fill`. A name `fill` has
    /// nothing for is left as it is written, and what is filled in is not read again for names
    /// of its own.
    ///
    /// # Panics
    ///
    /// Where neither the language nor the one it falls back to has words for `key`, which is a
    /// mistake in whatever asked, as the TypeScript site's `say` throws for it. Whoever cannot
    /// be sure asks `knows` first.
    #[must_use]
    pub fn say(&self, key: &str, fill: &HashMap<&str, &str>) -> String {
        let words = self
            .words_for(key)
            .unwrap_or_else(|| panic!("No words for {key}."));
        filled_in(words, fill)
    }
}

// Each `{name}` in `words` filled from `fill`. A name is the ASCII letters, digits and
// underscores the TypeScript site's `\w` takes, so a brace around anything else, such as a
// Greek word, is left as written; and a brace that does not close a name is passed over one
// character at a time, so that `{{name}` still fills the second.
fn filled_in(words: &str, fill: &HashMap<&str, &str>) -> String {
    let mut said = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find('{') {
        said.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let length = after
            .bytes()
            .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            .count();
        let name = &after[..length];
        match fill.get(name) {
            Some(value) if length > 0 && after[length..].starts_with('}') => {
                said.push_str(value);
                rest = &after[length + 1..];
            }
            _ => {
                said.push('{');
                rest = after;
            }
        }
    }
    said.push_str(rest);
    said
}
