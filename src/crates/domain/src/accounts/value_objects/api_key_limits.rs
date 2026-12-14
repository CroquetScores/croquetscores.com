//! How many requests a key may make a minute and a day, held with the key so that one can be
//! raised without any other changing.
//!
//! A limit is a whole number of requests above none: a key that may make none is a key that does
//! nothing, which revoking says better, and one that could make a fraction of a request is a
//! mistake in whoever typed it. The numbers are JavaScript's kind of number, as the limits were
//! first kept, so that one that is not a number at all, or is infinite, is refused, and one too
//! large to be counted exactly is kept as it was given.

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// What a key's limits' rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyLimitsField {
    /// The requests a minute.
    PerMinute,
    /// The requests a day.
    PerDay,
}

impl Field for ApiKeyLimitsField {
    fn name(self) -> &'static str {
        match self {
            Self::PerMinute => "perMinute",
            Self::PerDay => "perDay",
        }
    }
}

/// Every rule a key's limits can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyLimitsCode {
    /// The requests a minute are not a whole number above none.
    NoneAMinute,
    /// The requests a day are not a whole number above none.
    NoneADay,
}

impl Code for ApiKeyLimitsCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NoneAMinute => "ApiKeyLimits.NoneAMinute",
            Self::NoneADay => "ApiKeyLimits.NoneADay",
        }
    }
}

struct Given {
    per_minute: f64,
    per_day: f64,
}

// A whole number of requests above none, as JavaScript's `Number.isInteger` says whole. Not a
// number at all and infinity have no fraction that is nought, so neither is.
fn is_allowance(given: f64) -> bool {
    given.fract() == 0.0 && given > 0.0
}

type LimitRule = FieldRule<Given, ApiKeyLimitsField, ApiKeyLimitsCode>;

static LIMITS: Validator<Given, ApiKeyLimitsField, ApiKeyLimitsCode> = Validator::new(
    &[
        LimitRule {
            field: ApiKeyLimitsField::PerMinute,
            code: ApiKeyLimitsCode::NoneAMinute,
            is_broken_by: |given| !is_allowance(given.per_minute),
        },
        LimitRule {
            field: ApiKeyLimitsField::PerDay,
            code: ApiKeyLimitsCode::NoneADay,
            is_broken_by: |given| !is_allowance(given.per_day),
        },
    ],
    &[],
);

/// How many requests a key may make a minute and a day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApiKeyLimits {
    per_minute: f64,
    per_day: f64,
}

impl ApiKeyLimits {
    /// What a key is given when it is made.
    #[must_use]
    pub fn usual() -> Self {
        Self {
            per_minute: 60.0,
            per_day: 10_000.0,
        }
    }

    /// The limits given.
    ///
    /// # Errors
    ///
    /// The first rule broken, `ApiKeyLimits.NoneAMinute` or `ApiKeyLimits.NoneADay`.
    pub fn new(per_minute: f64, per_day: f64) -> Result<Self, ValidationError<ApiKeyLimitsCode>> {
        LIMITS.ensure_valid(&Given {
            per_minute,
            per_day,
        })?;
        Ok(Self {
            per_minute,
            per_day,
        })
    }

    /// How many requests a minute.
    #[must_use]
    pub fn per_minute(&self) -> f64 {
        self.per_minute
    }

    /// How many requests a day.
    #[must_use]
    pub fn per_day(&self) -> f64 {
        self.per_day
    }
}
