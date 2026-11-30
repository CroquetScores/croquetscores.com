//! What a team is called, the whole of it.
//!
//! Between 1 and 254 characters, counted as a reader counts them, kept as it was
//! typed, less the whitespace at its ends as the old site takes it off. As few as one,
//! as a competition's name: a team can be called by a letter alone as a block can.

use std::fmt;

use crate::common::characters_in::characters_in;
use crate::common::trim::trim;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

const MOST_CHARACTERS: usize = 254;

/// The one thing a team's name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamNameField {
    /// The name.
    Name,
}

impl Field for TeamNameField {
    fn name(self) -> &'static str {
        "name"
    }
}

/// Every rule a team's name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamNameCode {
    /// There is no name.
    Missing,
    /// It is longer than 254 characters.
    TooLong,
}

impl Code for TeamNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TeamName.Missing",
            Self::TooLong => "TeamName.TooLong",
        }
    }
}

type NameRule = FieldRule<String, TeamNameField, TeamNameCode>;

static NAMES: Validator<String, TeamNameField, TeamNameCode> = Validator::new(
    &[
        NameRule {
            field: TeamNameField::Name,
            code: TeamNameCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        NameRule {
            field: TeamNameField::Name,
            code: TeamNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
    ],
    &[],
);

/// The whole of what a team is called.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TeamName {
    given: String,
}

impl TeamName {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the name's and not
    /// the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `TeamName.Missing` or `TeamName.TooLong`.
    pub fn from(given: &str) -> Result<Self, ValidationError<TeamNameCode>> {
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
}

impl fmt::Display for TeamName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
