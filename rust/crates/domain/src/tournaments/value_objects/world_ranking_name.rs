//! The name a player is known by in the world rankings.
//!
//! Between 3 and 254 characters, counted as a reader counts them, as a person's name
//! may be, since it is one: refused with codes of its own, so that a form can tell it
//! from the player's name. It is optional: a field left blank says the player is known
//! in the rankings by their name, so there being none is not a mistake.
//!
//! Kept as it was typed, less the whitespace at its ends as the old site takes it off.

use std::fmt;

use crate::common::characters_in::characters_in;
use crate::common::trim::trim;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

const FEWEST_CHARACTERS: usize = 3;
const MOST_CHARACTERS: usize = 254;

/// The one thing a world ranking name is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldRankingNameField {
    /// The name.
    WorldRankingName,
}

impl Field for WorldRankingNameField {
    fn name(self) -> &'static str {
        "worldRankingName"
    }
}

/// Every rule a world ranking name can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldRankingNameCode {
    /// It is shorter than 3 characters.
    TooShort,
    /// It is longer than 254 characters.
    TooLong,
}

impl Code for WorldRankingNameCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::TooShort => "WorldRankingName.TooShort",
            Self::TooLong => "WorldRankingName.TooLong",
        }
    }
}

type NameRule = FieldRule<String, WorldRankingNameField, WorldRankingNameCode>;

static NAMES: Validator<String, WorldRankingNameField, WorldRankingNameCode> = Validator::new(
    &[
        NameRule {
            field: WorldRankingNameField::WorldRankingName,
            code: WorldRankingNameCode::TooShort,
            is_broken_by: |given| characters_in(given) < FEWEST_CHARACTERS,
        },
        NameRule {
            field: WorldRankingNameField::WorldRankingName,
            code: WorldRankingNameCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
    ],
    &[],
);

/// The name a player is known by in the world rankings.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorldRankingName {
    given: String,
}

impl WorldRankingName {
    /// `given` with its ends trimmed, or nothing where nothing is left: a field left
    /// blank says the player is known in the rankings by their name.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `WorldRankingName.TooShort` or `.TooLong`.
    pub fn from(given: &str) -> Result<Option<Self>, ValidationError<WorldRankingNameCode>> {
        let given = trim(given).to_owned();
        if given.is_empty() {
            return Ok(None);
        }
        NAMES.ensure_valid(&given)?;
        Ok(Some(Self { given }))
    }

    /// As it was given, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for WorldRankingName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
