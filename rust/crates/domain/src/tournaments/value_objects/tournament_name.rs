//! The name a tournament is known by.
//!
//! Between 3 and 254 characters, counted as a reader counts them, kept as it was typed
//! less the whitespace at its ends as the old site takes it off. A name all in lower
//! case or all in capitals looks like a mistake with the caps lock on and is refused.
//! A tournament is found at an address made from its name, and a name with no letter or
//! digit makes none, so it is refused too, so that the admin is told beside the name.

use std::fmt;

use crate::text::unicode::case::as_the_old_site_cases;
use crate::text::{can_make_a_slug, characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

const FEWEST_CHARACTERS: usize = 3;
const MOST_CHARACTERS: usize = 254;

// A letter has a case when it has a capital and a lower-case form that are not the
// same. Digits, punctuation and the letters of a script with no capitals have none, and
// so say nothing about how the name was typed: a name is all in one case only when it
// has a letter that has one, which is where its other case differs from it.
//
// Asked of the text as the old site cases it (common/unicode/case.rs), whose Unicode is older
// than the standard library's.
fn is_all_lower_case(text: &str) -> bool {
    let text = as_the_old_site_cases(text);
    let lower = text.to_lowercase();
    text == lower && lower != text.to_uppercase()
}

fn is_all_capitals(text: &str) -> bool {
    let text = as_the_old_site_cases(text);
    let upper = text.to_uppercase();
    text == upper && upper != text.to_lowercase()
}

/// The one thing a tournament's name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentNameField {
    /// The name.
    Name,
}

impl Field for TournamentNameField {
    fn name(self) -> &'static str {
        "name"
    }
}

/// Every rule a tournament's name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentNameCode {
    /// There is no name.
    Missing,
    /// It is shorter than 3 characters.
    TooShort,
    /// It is longer than 254 characters.
    TooLong,
    /// Every letter in it is lower case.
    AllLowerCase,
    /// Every letter in it is a capital.
    AllCapitals,
    /// A slug cannot be made of it.
    NoLetterOrDigit,
}

impl Code for TournamentNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TournamentName.Missing",
            Self::TooShort => "TournamentName.TooShort",
            Self::TooLong => "TournamentName.TooLong",
            Self::AllLowerCase => "TournamentName.AllLowerCase",
            Self::AllCapitals => "TournamentName.AllCapitals",
            Self::NoLetterOrDigit => "TournamentName.NoLetterOrDigit",
        }
    }
}

type NameRule = FieldRule<String, TournamentNameField, TournamentNameCode>;

static NAMES: Validator<String, TournamentNameField, TournamentNameCode> = Validator::new(
    &[
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::TooShort,
            is_broken_by: |given| !given.is_empty() && characters_in(given) < FEWEST_CHARACTERS,
        },
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::AllLowerCase,
            is_broken_by: |given| is_all_lower_case(given),
        },
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::AllCapitals,
            is_broken_by: |given| is_all_capitals(given),
        },
        // A tournament is found at an address made from its name, and a name with no
        // letter or digit makes none. Asked of the slug itself rather than of the name,
        // since a slug takes accents off.
        NameRule {
            field: TournamentNameField::Name,
            code: TournamentNameCode::NoLetterOrDigit,
            is_broken_by: |given| !given.is_empty() && !can_make_a_slug(given),
        },
    ],
    &[],
);

/// The name a tournament is known by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TournamentName {
    given: String,
}

impl TournamentName {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the name's and not
    /// the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, in the order of `TournamentNameCode`.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn new(given: &str) -> Result<Self, ValidationError<TournamentNameCode>> {
        let given = trim(given).to_owned();
        NAMES.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// As it was given, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for TournamentName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
