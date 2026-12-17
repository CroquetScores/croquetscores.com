//! What a commentary is called.
//!
//! A commentary has a title, which heads its page and is what a reader chooses it
//! by from the tournament's list of them. It is plain text, kept as it was typed,
//! HTML and Markdown among it if any was typed, and wherever it is shown it is shown
//! as the characters it is.
//!
//! It is between 1 and 100 characters, counted as a reader counts them, so that it
//! fits a line of the list on a phone. A commentary is found at a slug made from its
//! title, and a title with no letter or digit in it makes none, so such a title is
//! refused. That is asked of the slug itself and not of the title, since a slug
//! takes accents off.
//!
//! Whitespace at either end is taken off, so that a title of nothing but spaces
//! is missing.

use std::fmt;

use crate::text::{can_make_a_slug, characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

// So that a title fits a line of the list on a phone.
/// The most characters it may have, counted as a reader counts them.
pub const MOST_CHARACTERS: usize = 100;

/// The one thing a title is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentaryTitleField {
    /// The title.
    Title,
}

impl Field for CommentaryTitleField {
    fn name(self) -> &'static str {
        "title"
    }
}

/// Every rule a commentary's title can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentaryTitleCode {
    /// There is no title.
    Missing,
    /// It is longer than 100 characters.
    TooLong,
    /// A slug cannot be made of it.
    NoLetterOrDigit,
}

impl Code for CommentaryTitleCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "CommentaryTitle.Missing",
            Self::TooLong => "CommentaryTitle.TooLong",
            Self::NoLetterOrDigit => "CommentaryTitle.NoLetterOrDigit",
        }
    }
}

type TitleRule = FieldRule<String, CommentaryTitleField, CommentaryTitleCode>;

static TITLES: Validator<String, CommentaryTitleField, CommentaryTitleCode> = Validator::new(
    &[
        TitleRule {
            field: CommentaryTitleField::Title,
            code: CommentaryTitleCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        TitleRule {
            field: CommentaryTitleField::Title,
            code: CommentaryTitleCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
        // A commentary is found at a slug made from its title, and a title with no letter
        // or digit makes none. Asked of the slug itself rather than of the title,
        // since a slug takes accents off.
        TitleRule {
            field: CommentaryTitleField::Title,
            code: CommentaryTitleCode::NoLetterOrDigit,
            is_broken_by: |given| !given.is_empty() && !can_make_a_slug(given),
        },
    ],
    &[],
);

/// What a commentary is called.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommentaryTitle {
    given: String,
}

impl CommentaryTitle {
    /// `typed` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the title's and
    /// not the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `CommentaryTitle.Missing`, `.TooLong` or
    /// `.NoLetterOrDigit`.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn new(typed: &str) -> Result<Self, ValidationError<CommentaryTitleCode>> {
        let given = trim(typed).to_owned();
        TITLES.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// The title as it was typed, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for CommentaryTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
