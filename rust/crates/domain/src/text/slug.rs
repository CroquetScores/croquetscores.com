//! The part of an address that names one thing, made from its name.
//!
//! A slug is kept once it is made rather than made again from the name each
//! time it is wanted, so that a thing whose name is corrected is still found
//! where it was. Whether a slug is taken already is for whatever it names to
//! ask, since a slug does not know what else there is.
//!
//! What it makes has to be what the old site makes, since the old site reads it
//! back after a rollback and refuses what making one would not have given.

use std::fmt;
use std::str::FromStr;

use unicode_normalization::UnicodeNormalization;

mod unassigned;
mod word;

use unassigned::is_unassigned;
use word::is_part_of_a_word;

/// Why a writing is not a slug. Named by a code, as the old site names the rule
/// a writing breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlugError {
    /// There is nothing in it: a name with no letter or digit makes no slug.
    Empty,
    /// It is not what making a slug would have given.
    Malformed,
}

impl SlugError {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => "Slug.Empty",
            Self::Malformed => "Slug.Malformed",
        }
    }
}

impl fmt::Display for SlugError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for SlugError {}

// What lower case and taking apart give is the standard library's and the
// normalization crate's own Unicode, which is the toolchain's and not the old
// site's, and a newer toolchain can give another slug for a name with a letter
// that was cased or composed differently before. The scenarios keep one such
// letter (U+16EA0) so that a change in it is seen.
//
// Taken apart first, so that an accent is a mark of its own that can be taken
// off and a ligature or a full-width letter is the plain letters it stands for,
// and put back together last, so that a letter the taking apart split in two,
// as it does a Korean syllable, is one letter again.
//
// Only the accents written over and under letters in the Latin, Greek and
// Cyrillic scripts are taken off (U+0300 to U+036F): a mark in another script,
// such as a vowel sign in Devanagari, is part of the letter rather than
// decoration on it, and taking it off would spell a different word.
//
// A character Unicode 17.0 does not know is a break before any of that, as it is to
// the old site: its runtime knows no more, so such a character is no letter, mark or
// number there, and left to the port's newer tables it would be taken apart into
// letters that the old site never sees (unassigned.rs).
fn slug_of(name: &str) -> String {
    let without_accents: String = name
        .chars()
        .map(|character| {
            if is_unassigned(character) {
                ' '
            } else {
                character
            }
        })
        .nfkd()
        .filter(|character| !('\u{300}'..='\u{36f}').contains(character))
        .collect();
    without_accents
        .to_lowercase()
        .split(|character| !is_part_of_a_word(character))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .nfc()
        .collect()
}

/// `text` as a name is looked for by it, and as a name is kept to be looked in: with its accents
/// off, in lower case, and with whatever separates its words made one space. The words are the
/// slug's, so that what a search finds by and what an address is made of never disagree about
/// where a word ends.
#[must_use]
pub fn folded_for_search(text: &str) -> String {
    slug_of(text).replace('-', " ")
}

/// Whether a slug can be made of `name`, as [`Slug::from_name`] would make it. Asked of
/// the slug itself rather than of the name, since a slug takes accents off, and a name
/// of nothing but one has a letter in it as typed and none once the slug is made.
///
/// Only `Slug.Empty` says no slug can be made. A slug that making one gave and reading
/// it back refuses is a fault in the site, as it is to the old site, which rethrows it
/// rather than tell the reader their name has no letter or digit.
///
/// # Panics
///
/// Where a slug made of `name` is not one that reading it back accepts.
#[must_use]
pub(crate) fn can_make_a_slug(name: &str) -> bool {
    match Slug::from_name(name) {
        Ok(_) => true,
        Err(SlugError::Empty) => false,
        Err(SlugError::Malformed) => {
            panic!("the slug made of {name:?} is not one that reading it back accepts")
        }
    }
}

/// A slug.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

impl Slug {
    /// The slug made from `name`.
    ///
    /// # Errors
    ///
    /// `Slug.Empty` when the name has no letter or digit in it.
    pub fn from_name(name: &str) -> Result<Self, SlugError> {
        Self::from_str(&slug_of(name))
    }

    /// The slug as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Slug {
    type Err = SlugError;

    /// The slug written as `written`, which is a slug when making a slug from it
    /// gives it back: so what is read is only ever what making one would have
    /// given, and there is one statement of what a slug looks like rather than
    /// a second that could come to disagree.
    ///
    /// # Errors
    ///
    /// `Slug.Empty` where it is empty, and `Slug.Malformed` where making a slug
    /// from it would give something else.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        if written.is_empty() {
            Err(SlugError::Empty)
        } else if slug_of(written) == written {
            Ok(Self(written.to_owned()))
        } else {
            Err(SlugError::Malformed)
        }
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
