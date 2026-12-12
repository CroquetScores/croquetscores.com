//! The name a competition is known by.
//!
//! Between 1 and 254 characters, counted as a reader counts them, kept as it was typed,
//! less the whitespace at its ends as the old site takes it off. There is no fewest
//! beyond one: a block is often called by a letter alone, and "A" is a whole name for
//! one. A competition is found at a slug made from its name, and a name with no letter
//! or digit makes none, so it is refused.

use std::fmt;

use unicode_segmentation::UnicodeSegmentation;

use crate::text::{can_make_a_slug, characters_in, is_whitespace, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

const MOST_CHARACTERS: usize = 254;

/// The one thing a competition's name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionNameField {
    /// The name.
    Name,
}

impl Field for CompetitionNameField {
    fn name(self) -> &'static str {
        "name"
    }
}

/// Every rule a competition's name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionNameCode {
    /// There is no name.
    Missing,
    /// It is longer than 254 characters.
    TooLong,
    /// A slug cannot be made of it.
    NoLetterOrDigit,
}

impl Code for CompetitionNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "CompetitionName.Missing",
            Self::TooLong => "CompetitionName.TooLong",
            Self::NoLetterOrDigit => "CompetitionName.NoLetterOrDigit",
        }
    }
}

type NameRule = FieldRule<String, CompetitionNameField, CompetitionNameCode>;

static NAMES: Validator<String, CompetitionNameField, CompetitionNameCode> = Validator::new(
    &[
        NameRule {
            field: CompetitionNameField::Name,
            code: CompetitionNameCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        NameRule {
            field: CompetitionNameField::Name,
            code: CompetitionNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
        // A competition is found at a slug made from its name, and a name with no letter
        // or digit makes none, which would otherwise fail where the slug is made. Asked
        // of the slug itself, since a slug takes accents off.
        NameRule {
            field: CompetitionNameField::Name,
            code: CompetitionNameCode::NoLetterOrDigit,
            is_broken_by: |given| !given.is_empty() && !can_make_a_slug(given),
        },
    ],
    &[],
);

/// The name a competition is known by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompetitionName {
    given: String,
}

impl CompetitionName {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the name's and not
    /// the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `CompetitionName.Missing`, `.TooLong` or `.NoLetterOrDigit`.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn new(given: &str) -> Result<Self, ValidationError<CompetitionNameCode>> {
        let given = trim(given).to_owned();
        NAMES.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// As it was given, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }

    /// How many characters it has, as a reader counts them.
    #[must_use]
    pub fn length(&self) -> usize {
        characters_in(&self.given)
    }

    /// The name with a number after it, such as "KO (1)". A name too long to take the
    /// number is cut short to make room for it, by characters as a reader counts them,
    /// since a name made too long by the number would be refused, and the number is what
    /// tells it from the others.
    ///
    /// # Errors
    ///
    /// Whatever a name with the number would be refused for, which only a number too
    /// large for the room can be.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn numbered(&self, number: u32) -> Result<Self, ValidationError<CompetitionNameCode>> {
        let suffix = format!(" ({number})");
        // Room and cut are both in characters as a reader counts them, which is how the
        // rules count a name (characters_in.rs), so a name cut to fit is never refused.
        let room = MOST_CHARACTERS.saturating_sub(characters_in(&suffix));
        let kept: String = self.given.graphemes(true).take(room).collect();
        // Cutting can leave a space before the number that would be doubled.
        // As the old site's trimEnd, which is not the standard library's (trim.rs).
        Self::new(&format!("{}{suffix}", kept.trim_end_matches(is_whitespace)))
    }
}

impl fmt::Display for CompetitionName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
