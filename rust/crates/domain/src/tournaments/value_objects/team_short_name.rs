//! What a team is called where there is room for little more than a word.
//!
//! Between 1 and 10 characters, counted as a reader counts them: enough for a country's
//! code or a short word, and two of them either side of " v " still fit the section bar
//! on a phone. Kept as it was typed, less the whitespace at its ends as the old site
//! takes it off. Unlike a tournament's name, one all in capitals is not refused: it is
//! most often a code, and a code is written in capitals.
//!
//! A team is found at an address made from its short name, and an address is made of
//! letters and digits, so one with neither is refused.

use std::fmt;

use crate::common::characters_in::characters_in;
use crate::common::trim::trim;
use crate::common::unicode::letter_or_number::is_letter_or_number;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

const MOST_CHARACTERS: usize = 10;

/// The one thing a team's short name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamShortNameField {
    /// The short name.
    ShortName,
}

impl Field for TeamShortNameField {
    fn name(self) -> &'static str {
        "shortName"
    }
}

/// Every rule a team's short name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamShortNameCode {
    /// There is no name.
    Missing,
    /// It is longer than 10 characters.
    TooLong,
    /// It has neither a letter nor a digit in it.
    NoLetterOrDigit,
}

impl Code for TeamShortNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TeamShortName.Missing",
            Self::TooLong => "TeamShortName.TooLong",
            Self::NoLetterOrDigit => "TeamShortName.NoLetterOrDigit",
        }
    }
}

type ShortNameRule = FieldRule<String, TeamShortNameField, TeamShortNameCode>;

static SHORT_NAMES: Validator<String, TeamShortNameField, TeamShortNameCode> = Validator::new(
    &[
        ShortNameRule {
            field: TeamShortNameField::ShortName,
            code: TeamShortNameCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        ShortNameRule {
            field: TeamShortNameField::ShortName,
            code: TeamShortNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
        // The team is found at an address made from its short name, and an address is
        // made of letters and digits: one with neither would leave the team nowhere to
        // be found. Letters and digits as the old site's runtime knows them.
        ShortNameRule {
            field: TeamShortNameField::ShortName,
            code: TeamShortNameCode::NoLetterOrDigit,
            is_broken_by: |given| !given.is_empty() && !given.chars().any(is_letter_or_number),
        },
    ],
    &[],
);

/// What a team is called where there is room for little more than a word.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TeamShortName {
    given: String,
}

impl TeamShortName {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the short name's and
    /// not the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `TeamShortName.Missing`, `.TooLong` or `.NoLetterOrDigit`.
    pub fn from(given: &str) -> Result<Self, ValidationError<TeamShortNameCode>> {
        let given = trim(given).to_owned();
        SHORT_NAMES.ensure_valid(&given)?;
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
}

impl fmt::Display for TeamShortName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
