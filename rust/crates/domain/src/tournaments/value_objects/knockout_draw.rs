//! The shape of a knockout's draw: how many places it has, and what each of its rounds is
//! the best of, the first round first. Which player is in which place, and where the byes
//! go, are the draw's own and not its shape's.

use std::fmt;

use super::best_of::{BestOf, BestOfCode};
use crate::validation::{
    Code, Field, FieldRule, SpanningRule, ValidationError, Validator, is_safe_integer,
};

const FEWEST_PLACES: f64 = 2.0;

/// What a draw's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnockoutDrawField {
    /// How many places there are.
    Places,
    /// What each round is the best of.
    Rounds,
}

impl Field for KnockoutDrawField {
    fn name(self) -> &'static str {
        match self {
            Self::Places => "places",
            Self::Rounds => "rounds",
        }
    }
}

/// Every rule the shape of a knockout's draw can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnockoutDrawCode {
    /// There are fewer than 2 places.
    TooFewPlaces,
    /// The places do not halve exactly down to one.
    PlacesDoNotHalve,
    /// There are not as many rounds as the places make.
    WrongNumberOfRounds,
    /// A round is the best of an even number.
    EvenBestOf,
}

impl Code for KnockoutDrawCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::TooFewPlaces => "KnockoutDraw.TooFewPlaces",
            Self::PlacesDoNotHalve => "KnockoutDraw.PlacesDoNotHalve",
            Self::WrongNumberOfRounds => "KnockoutDraw.WrongNumberOfRounds",
            Self::EvenBestOf => "KnockoutDraw.EvenBestOf",
        }
    }
}

/// Why a draw could not be made: a round is not a best-of, or the shape is not a draw's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnockoutDrawError {
    /// A round's best-of could not be one.
    BestOf(ValidationError<BestOfCode>),
    /// The shape of the draw is wrong.
    Draw(ValidationError<KnockoutDrawCode>),
}

impl KnockoutDrawError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::BestOf(refusal) => refusal.code().as_str(),
            Self::Draw(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for KnockoutDrawError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for KnockoutDrawError {}

struct Candidate {
    places: f64,
    rounds: Vec<BestOf>,
}

// A number halves exactly down to one when it is a power of two. Asked of its logarithm
// rather than of its bits.
#[expect(
    clippy::float_cmp,
    reason = "a power of two and a whole number below 2^53 are both held exactly, so equal is equal"
)]
fn halves_down_to_one(places: f64) -> bool {
    is_safe_integer(places) && places > 0.0 && 2f64.powf(places.log2().round()) == places
}

type DrawRule = FieldRule<Candidate, KnockoutDrawField, KnockoutDrawCode>;

static DRAWS: Validator<Candidate, KnockoutDrawField, KnockoutDrawCode> = Validator::new(
    &[
        DrawRule {
            field: KnockoutDrawField::Places,
            code: KnockoutDrawCode::TooFewPlaces,
            // Written so that a number that is not one is too few as well.
            is_broken_by: |candidate| candidate.places.is_nan() || candidate.places < FEWEST_PLACES,
        },
        DrawRule {
            field: KnockoutDrawField::Places,
            code: KnockoutDrawCode::PlacesDoNotHalve,
            is_broken_by: |candidate| {
                candidate.places >= FEWEST_PLACES && !halves_down_to_one(candidate.places)
            },
        },
        DrawRule {
            field: KnockoutDrawField::Rounds,
            code: KnockoutDrawCode::EvenBestOf,
            is_broken_by: |candidate| candidate.rounds.iter().any(|round| !round.is_odd()),
        },
    ],
    &[SpanningRule {
        reads: &[KnockoutDrawField::Places, KnockoutDrawField::Rounds],
        code: KnockoutDrawCode::WrongNumberOfRounds,
        #[expect(
            clippy::cast_precision_loss,
            clippy::float_cmp,
            reason = "a draw's rounds are few, and the log of a power of two is whole and exact"
        )]
        is_broken_by: |candidate| candidate.rounds.len() as f64 != candidate.places.log2(),
    }],
);

/// The shape of a knockout's draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnockoutDraw {
    places: u64,
    rounds: Vec<BestOf>,
}

impl KnockoutDraw {
    /// A draw of `places` places whose rounds are the best of `rounds`, the first round
    /// first.
    ///
    /// Each best-of is made first, so that one that could not be a best-of is refused as a
    /// best-of is, whatever else is wrong with the draw.
    ///
    /// # Errors
    ///
    /// The first rule a round's best-of breaks, or else the first rule the draw breaks.
    pub fn new(places: f64, rounds: &[f64]) -> Result<Self, KnockoutDrawError> {
        let rounds = rounds
            .iter()
            .map(|games| BestOf::new(*games).map_err(KnockoutDrawError::BestOf))
            .collect::<Result<Vec<_>, _>>()?;
        let candidate = Candidate { places, rounds };
        DRAWS
            .ensure_valid(&candidate)
            .map_err(KnockoutDrawError::Draw)?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "places are a power of two from 2 up that is exactly held, so a whole number"
        )]
        let places = candidate.places as u64;
        Ok(Self {
            places,
            rounds: candidate.rounds,
        })
    }

    /// How many places there are.
    #[must_use]
    pub fn places(&self) -> u64 {
        self.places
    }

    /// What each round is the best of, the first round first.
    #[must_use]
    pub fn rounds(&self) -> &[BestOf] {
        &self.rounds
    }
}
