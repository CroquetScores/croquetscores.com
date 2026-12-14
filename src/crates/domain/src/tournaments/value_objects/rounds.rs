//! How many rounds a block is played in: how many matches of its best-of each pair of
//! its players play. Every block says; a block played once is a block played in 1.

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator, is_safe_integer};

/// The one thing a number of rounds is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundsField {
    /// The number of rounds.
    Rounds,
}

impl Field for RoundsField {
    fn name(self) -> &'static str {
        "rounds"
    }
}

/// Every rule a number of rounds can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundsCode {
    /// It is not a whole number the old site's language holds exactly.
    NotWhole,
    /// It is less than 1.
    TooSmall,
}

impl Code for RoundsCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotWhole => "Rounds.NotWhole",
            Self::TooSmall => "Rounds.TooSmall",
        }
    }
}

type NumberRule = FieldRule<f64, RoundsField, RoundsCode>;

// A whole number the platform holds exactly, as an order is, so that the number kept is
// the number that was given.
static NUMBERS: Validator<f64, RoundsField, RoundsCode> = Validator::new(
    &[
        NumberRule {
            field: RoundsField::Rounds,
            code: RoundsCode::NotWhole,
            is_broken_by: |given| !is_safe_integer(*given),
        },
        NumberRule {
            field: RoundsField::Rounds,
            code: RoundsCode::TooSmall,
            is_broken_by: |given| *given < 1.0,
        },
    ],
    &[],
);

/// How many rounds a block is played in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rounds {
    count: u64,
}

impl Rounds {
    /// `given` as a number of rounds.
    ///
    /// # Errors
    ///
    /// `Rounds.NotWhole` or `Rounds.TooSmall`, the first it breaks.
    pub fn new(given: f64) -> Result<Self, ValidationError<RoundsCode>> {
        NUMBERS.ensure_valid(&given)?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole number from 1 up that is exactly held, so it is a count"
        )]
        let count = given as u64;
        Ok(Self { count })
    }

    /// The number.
    #[must_use]
    pub fn count(self) -> u64 {
        self.count
    }
}
