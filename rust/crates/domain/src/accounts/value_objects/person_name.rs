//! The name an account is known by.
//!
//! Between 3 and 254 characters, counted as a reader counts them, kept as it was typed,
//! less the whitespace at its ends as the old site takes it off. Nothing is asked of a
//! name but its length: people's names are not a shape rules can be written for, and
//! every rule written for them turns somebody away.

use std::fmt;

use crate::text::{characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

const FEWEST_CHARACTERS: usize = 3;
const MOST_CHARACTERS: usize = 254;

/// The one thing a person's name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonNameField {
    /// The name.
    Name,
}

impl Field for PersonNameField {
    fn name(self) -> &'static str {
        "name"
    }
}

/// Every rule a person's name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonNameCode {
    /// There is no name.
    Missing,
    /// It is shorter than 3 characters.
    TooShort,
    /// It is longer than 254 characters.
    TooLong,
}

impl Code for PersonNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "PersonName.Missing",
            Self::TooShort => "PersonName.TooShort",
            Self::TooLong => "PersonName.TooLong",
        }
    }
}

type NameRule = FieldRule<String, PersonNameField, PersonNameCode>;

static NAMES: Validator<String, PersonNameField, PersonNameCode> = Validator::new(
    &[
        NameRule {
            field: PersonNameField::Name,
            code: PersonNameCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        NameRule {
            field: PersonNameField::Name,
            code: PersonNameCode::TooShort,
            is_broken_by: |given| !given.is_empty() && characters_in(given) < FEWEST_CHARACTERS,
        },
        NameRule {
            field: PersonNameField::Name,
            code: PersonNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
    ],
    &[],
);

/// The name an account is known by.
///
/// Its `Debug` leaves the name out, since it is the person's own, and whatever holds one is
/// then written out without it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PersonName {
    given: String,
}

impl PersonName {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the name's and not
    /// the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `PersonName.Missing`, `.TooShort` or `.TooLong`.
    pub fn new(given: &str) -> Result<Self, ValidationError<PersonNameCode>> {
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

impl fmt::Display for PersonName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}

impl fmt::Debug for PersonName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("PersonName").finish_non_exhaustive()
    }
}
