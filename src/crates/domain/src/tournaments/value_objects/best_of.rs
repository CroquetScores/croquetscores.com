//! How many games a match is the best of. It may be even: in a block or a Swiss a match
//! shared one each is a result like any other. Whether it has to be odd is for whatever
//! needs a winner of every match to ask.

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator, is_safe_integer};

/// The one thing a best-of is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BestOfField {
    /// The best-of.
    Games,
}

impl Field for BestOfField {
    fn name(self) -> &'static str {
        "games"
    }
}

/// Every rule a best-of can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BestOfCode {
    /// It is not a whole number the old site's language holds exactly.
    NotWhole,
    /// It is less than 1.
    TooSmall,
}

impl Code for BestOfCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NotWhole => "BestOf.NotWhole",
            Self::TooSmall => "BestOf.TooSmall",
        }
    }
}

type NumberRule = FieldRule<f64, BestOfField, BestOfCode>;

// A whole number the platform holds exactly, as an order is, so that the number kept is
// the number that was given.
static NUMBERS: Validator<f64, BestOfField, BestOfCode> = Validator::new(
    &[
        NumberRule {
            field: BestOfField::Games,
            code: BestOfCode::NotWhole,
            is_broken_by: |given| !is_safe_integer(*given),
        },
        NumberRule {
            field: BestOfField::Games,
            code: BestOfCode::TooSmall,
            is_broken_by: |given| *given < 1.0,
        },
    ],
    &[],
);

/// How many games a match is the best of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BestOf {
    count: u64,
}

impl BestOf {
    /// `given` as a best-of.
    ///
    /// # Errors
    ///
    /// `BestOf.NotWhole` or `BestOf.TooSmall`, the first it breaks.
    pub fn new(given: f64) -> Result<Self, ValidationError<BestOfCode>> {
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

    /// Whether it is odd.
    #[must_use]
    pub fn is_odd(self) -> bool {
        self.count % 2 == 1
    }
}
