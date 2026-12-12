//! How many matches a test is expected to have, so that whoever reads its scores can see
//! how far through it is. It is a limit on the matches the test starts: a game that would
//! start another is refused, while those started are played out to their best-of.

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator, is_safe_integer};

/// The one thing a number of matches is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedMatchesField {
    /// The number of matches.
    ExpectedMatches,
}

impl Field for ExpectedMatchesField {
    fn name(self) -> &'static str {
        "expectedMatches"
    }
}

/// Every rule a number of matches can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedMatchesCode {
    /// It is not a whole number the old site's language holds exactly.
    NotWhole,
    /// It is less than 1.
    TooSmall,
}

impl Code for ExpectedMatchesCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotWhole => "ExpectedMatches.NotWhole",
            Self::TooSmall => "ExpectedMatches.TooSmall",
        }
    }
}

type NumberRule = FieldRule<f64, ExpectedMatchesField, ExpectedMatchesCode>;

// A whole number the platform holds exactly, as an order is, so that the number kept is
// the number that was given.
static NUMBERS: Validator<f64, ExpectedMatchesField, ExpectedMatchesCode> = Validator::new(
    &[
        NumberRule {
            field: ExpectedMatchesField::ExpectedMatches,
            code: ExpectedMatchesCode::NotWhole,
            is_broken_by: |given| !is_safe_integer(*given),
        },
        NumberRule {
            field: ExpectedMatchesField::ExpectedMatches,
            code: ExpectedMatchesCode::TooSmall,
            is_broken_by: |given| *given < 1.0,
        },
    ],
    &[],
);

/// How many matches a test is expected to have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpectedMatches {
    count: u64,
}

impl ExpectedMatches {
    /// `given` as a number of matches.
    ///
    /// # Errors
    ///
    /// `ExpectedMatches.NotWhole` or `ExpectedMatches.TooSmall`, the first it breaks.
    pub fn new(given: f64) -> Result<Self, ValidationError<ExpectedMatchesCode>> {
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
