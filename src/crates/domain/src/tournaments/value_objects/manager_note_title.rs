//! What a manager's note is called.
//!
//! A note a tournament's managers write has a title, as an issue on GitHub has: what
//! a reader sees of it in the tournament's list of notes, and the heading it is read
//! under. It is plain text, kept as it was typed, HTML and Markdown among it if any
//! was typed, and wherever it is shown it is shown as the characters it is.
//!
//! It is between 1 and 100 characters, counted as a reader counts them, so that it
//! fits a line of the list on a phone. A note is found at a slug made from its
//! title, and a title with no letter or digit in it makes none, so such a title is
//! refused. That is asked of the slug itself and not of the title, since a slug
//! takes accents off.
//!
//! Whitespace at either end is taken off, so that a title of nothing but spaces
//! is missing.

use std::fmt;

use crate::text::{can_make_a_slug, characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

// As a commentary's title, so that a title fits a line of the list on a phone.
/// The most characters it may have, counted as a reader counts them.
pub const MOST_CHARACTERS: usize = 100;

/// The one thing a title is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerNoteTitleField {
    /// The title.
    Title,
}

impl Field for ManagerNoteTitleField {
    fn name(self) -> &'static str {
        "title"
    }
}

/// Every rule a manager's note's title can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerNoteTitleCode {
    /// There is no title.
    Missing,
    /// It is longer than 100 characters.
    TooLong,
    /// A slug cannot be made of it.
    NoLetterOrDigit,
}

impl Code for ManagerNoteTitleCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "ManagerNoteTitle.Missing",
            Self::TooLong => "ManagerNoteTitle.TooLong",
            Self::NoLetterOrDigit => "ManagerNoteTitle.NoLetterOrDigit",
        }
    }
}

type TitleRule = FieldRule<String, ManagerNoteTitleField, ManagerNoteTitleCode>;

static TITLES: Validator<String, ManagerNoteTitleField, ManagerNoteTitleCode> = Validator::new(
    &[
        TitleRule {
            field: ManagerNoteTitleField::Title,
            code: ManagerNoteTitleCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        TitleRule {
            field: ManagerNoteTitleField::Title,
            code: ManagerNoteTitleCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
        // A note is found at a slug made from its title, and a title with no letter
        // or digit makes none. Asked of the slug itself rather than of the title,
        // since a slug takes accents off.
        TitleRule {
            field: ManagerNoteTitleField::Title,
            code: ManagerNoteTitleCode::NoLetterOrDigit,
            is_broken_by: |given| !given.is_empty() && !can_make_a_slug(given),
        },
    ],
    &[],
);

/// What a manager's note is called.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ManagerNoteTitle {
    given: String,
}

impl ManagerNoteTitle {
    /// `typed` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the title's and
    /// not the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `ManagerNoteTitle.Missing`, `.TooLong` or
    /// `.NoLetterOrDigit`.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn new(typed: &str) -> Result<Self, ValidationError<ManagerNoteTitleCode>> {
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

impl fmt::Display for ManagerNoteTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
