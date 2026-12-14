//! A player's hoops over their target in an Advantage Golf Croquet game, as the whole
//! percentage Croquet England publishes for it.
//!
//! The percentage is rounded to the nearest whole number, and up where it falls exactly
//! halfway. That is not a choice made here: every cell of the three published tables
//! (Standard, Long and Short, for targets 3 to 20) was checked and each is rounded that
//! way, including the eight that are exactly halfway. Working it out the same way means a
//! game is never kept with a percentage that differs from the table's.

use std::fmt;
use std::str::FromStr;

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator, is_safe_integer};

/// What a scoring fraction's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoringFractionField {
    /// The hoops the player has.
    Hoops,
    /// The hoops the player is aiming for.
    Target,
}

impl Field for ScoringFractionField {
    fn name(self) -> &'static str {
        match self {
            Self::Hoops => "hoops",
            Self::Target => "target",
        }
    }
}

/// Every rule a scoring fraction can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoringFractionCode {
    /// The hoops are not a whole number held exactly.
    HoopsNotWhole,
    /// The hoops are below 0.
    HoopsNegative,
    /// The target is not a whole number held exactly.
    TargetNotWhole,
    /// The target is below 1.
    TargetTooSmall,
    /// There are more hoops than the target.
    HoopsAboveTarget,
}

impl Code for ScoringFractionCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::HoopsNotWhole => "ScoringFraction.HoopsNotWhole",
            Self::HoopsNegative => "ScoringFraction.HoopsNegative",
            Self::TargetNotWhole => "ScoringFraction.TargetNotWhole",
            Self::TargetTooSmall => "ScoringFraction.TargetTooSmall",
            Self::HoopsAboveTarget => "ScoringFraction.HoopsAboveTarget",
        }
    }
}

struct Given {
    hoops: f64,
    target: f64,
}

type FractionRule = FieldRule<Given, ScoringFractionField, ScoringFractionCode>;

// Whole numbers the platform holds exactly, so that the hoops and target kept are the ones
// that were given. The order is the order the rules are named in: a target is judged before
// the hoops are compared with it.
static GIVEN: Validator<Given, ScoringFractionField, ScoringFractionCode> = Validator::new(
    &[
        FractionRule {
            field: ScoringFractionField::Hoops,
            code: ScoringFractionCode::HoopsNotWhole,
            is_broken_by: |given| !is_safe_integer(given.hoops),
        },
        FractionRule {
            field: ScoringFractionField::Hoops,
            code: ScoringFractionCode::HoopsNegative,
            is_broken_by: |given| given.hoops < 0.0,
        },
        FractionRule {
            field: ScoringFractionField::Target,
            code: ScoringFractionCode::TargetNotWhole,
            is_broken_by: |given| !is_safe_integer(given.target),
        },
        FractionRule {
            field: ScoringFractionField::Target,
            code: ScoringFractionCode::TargetTooSmall,
            is_broken_by: |given| given.target < 1.0,
        },
        FractionRule {
            field: ScoringFractionField::Hoops,
            code: ScoringFractionCode::HoopsAboveTarget,
            is_broken_by: |given| given.hoops > given.target,
        },
    ],
    &[],
);

/// A player's hoops over their target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScoringFraction {
    hoops: u64,
    target: u64,
    won: bool,
}

impl ScoringFraction {
    /// The scoring fraction of `hoops` against `target`, the winner's where `won` says it
    /// was declared, as a score's mark is: a game that leaves both sides on the same
    /// fraction is won by whoever is so declared.
    ///
    /// # Errors
    ///
    /// The first rule broken.
    pub fn new(
        hoops: f64,
        target: f64,
        won: bool,
    ) -> Result<Self, ValidationError<ScoringFractionCode>> {
        GIVEN.ensure_valid(&Given { hoops, target })?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole numbers held exactly, so they fit"
        )]
        Ok(Self {
            hoops: hoops as u64,
            target: target as u64,
            won,
        })
    }

    /// How many hoops the player has.
    #[must_use]
    pub fn hoops(&self) -> u64 {
        self.hoops
    }

    /// How many hoops the player is aiming for.
    #[must_use]
    pub fn target(&self) -> u64 {
        self.target
    }

    /// Whether it is the winner's, declared as such.
    #[must_use]
    pub fn won(&self) -> bool {
        self.won
    }

    /// The percentage, a whole number from 0 to 100, worked out as the old site works it
    /// out, in the old site's numbers, so that a game is never kept with a percentage that
    /// differs from what it says.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "hoops and a target are whole numbers below 2^53, so held exactly"
    )]
    pub fn percentage(&self) -> f64 {
        ((200.0 * self.hoops as f64 + self.target as f64) / (2.0 * self.target as f64)).floor()
    }
}

/// As a game's score is written: `83% (5/6)`, and `50% (3/6) w` where declared.
impl fmt::Display for ScoringFraction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}% ({}/{}){}",
            self.percentage(),
            self.hoops,
            self.target,
            if self.won { " w" } else { "" }
        )
    }
}

/// What a text that is not a scoring fraction as a game keeps one is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAScoringFraction;

impl fmt::Display for NotAScoringFraction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The text is not a scoring fraction as a game keeps one.")
    }
}

impl std::error::Error for NotAScoringFraction {}

impl FromStr for ScoringFraction {
    type Err = NotAScoringFraction;

    /// The scoring fraction `written` is, as a game keeps one. Only what
    /// [`Display`](fmt::Display) writes is read: a percentage that is not the one its hoops
    /// and target make, or hoops and a target that cannot make a fraction, are no scoring
    /// fraction, and are never taken for the nearest.
    ///
    /// # Errors
    ///
    /// [`NotAScoringFraction`] where it is not written so.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        read(written).ok_or(NotAScoringFraction)
    }
}

// Every way a text can fail to be a scoring fraction is the same refusal, so it is read with
// `?` on options and refused once, where it is given back.
#[expect(
    clippy::float_cmp,
    reason = "both are whole numbers below 2^53, held exactly, so equal is equal"
)]
fn read(written: &str) -> Option<ScoringFraction> {
    let (percentage, rest) = written.split_once("% (")?;
    let (hoops, rest) = rest.split_once('/')?;
    let (target, rest) = rest.split_once(')')?;
    let won = match rest {
        "" => false,
        " w" => true,
        _ => return None,
    };
    let digits = |text: &str| -> Option<f64> {
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse::<f64>().ok())
            .flatten()
    };
    let fraction = ScoringFraction::new(digits(hoops)?, digits(target)?, won).ok()?;
    (fraction.percentage() == digits(percentage)?).then_some(fraction)
}
