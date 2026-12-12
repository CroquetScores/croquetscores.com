//! Where a tournament is found: the year it starts, the code of its sport and a slug of
//! its name, as "2026/ac/spring-open".
//!
//! Whether an address is taken is not the address's to know, since it does not know what
//! else there is. The tournament asks.

use std::fmt;
use std::str::FromStr;

use super::sport::{Sport, SportCode};
use crate::read_only_date::ReadOnlyDate;
use crate::text::{Slug, SlugError};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator, is_safe_integer};

const EARLIEST_YEAR: f64 = 1000.0;
const LATEST_YEAR: f64 = 9999.0;

/// What an address's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentAddressField {
    /// The year.
    Year,
    /// What was written.
    Written,
}

impl Field for TournamentAddressField {
    fn name(self) -> &'static str {
        match self {
            Self::Year => "year",
            Self::Written => "written",
        }
    }
}

/// Every rule a tournament address can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentAddressCode {
    /// Nothing was written.
    Missing,
    /// It is not a year, a sport and a slug with a slash between each.
    Malformed,
    /// The year is not one a tournament can start in.
    YearOutOfRange,
}

impl Code for TournamentAddressCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TournamentAddress.Missing",
            Self::Malformed => "TournamentAddress.Malformed",
            Self::YearOutOfRange => "TournamentAddress.YearOutOfRange",
        }
    }
}

/// Why an address could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentAddressError {
    /// The address is wrong.
    Address(ValidationError<TournamentAddressCode>),
    /// Its sport is not one.
    Sport(ValidationError<SportCode>),
    /// Its slug is not one.
    Slug(SlugError),
}

impl TournamentAddressError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Address(refusal) => refusal.code().as_str(),
            Self::Sport(refusal) => refusal.code().as_str(),
            Self::Slug(refusal) => refusal.code(),
        }
    }
}

impl fmt::Display for TournamentAddressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TournamentAddressError {}

type YearRule = FieldRule<f64, TournamentAddressField, TournamentAddressCode>;

static YEARS: Validator<f64, TournamentAddressField, TournamentAddressCode> = Validator::new(
    &[YearRule {
        field: TournamentAddressField::Year,
        code: TournamentAddressCode::YearOutOfRange,
        is_broken_by: |year| {
            !is_safe_integer(*year) || *year < EARLIEST_YEAR || *year > LATEST_YEAR
        },
    }],
    &[],
);

// Four digits, the first of them not a nought, since only a year written that way is one
// making an address would have given.
fn is_four_digits(written: &str) -> bool {
    let bytes = written.as_bytes();
    bytes.len() == 4
        && (b'1'..=b'9').contains(&bytes[0])
        && bytes[1..].iter().all(u8::is_ascii_digit)
}

type WritingRule = FieldRule<String, TournamentAddressField, TournamentAddressCode>;

// Only the shape of the writing is asked here. Whether its sport and its slug are one is the
// sport's and the slug's to say, so that each is refused as it would be on its own.
static WRITINGS: Validator<String, TournamentAddressField, TournamentAddressCode> = Validator::new(
    &[
        WritingRule {
            field: TournamentAddressField::Written,
            code: TournamentAddressCode::Missing,
            is_broken_by: |written| written.is_empty(),
        },
        WritingRule {
            field: TournamentAddressField::Written,
            code: TournamentAddressCode::Malformed,
            is_broken_by: |written| {
                if written.is_empty() {
                    return false;
                }
                let parts: Vec<&str> = written.split('/').collect();
                parts.len() != 3 || !is_four_digits(parts[0])
            },
        },
    ],
    &[],
);

/// Where a tournament is found.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TournamentAddress {
    year: u16,
    sport: Sport,
    slug: Slug,
}

impl TournamentAddress {
    /// The address of a tournament starting in `year`, played in `sport` and named by
    /// `slug`.
    ///
    /// # Errors
    ///
    /// `TournamentAddress.YearOutOfRange` when the year is not written in four digits.
    pub fn new(
        year: f64,
        sport: Sport,
        slug: Slug,
    ) -> Result<Self, ValidationError<TournamentAddressCode>> {
        YEARS.ensure_valid(&year)?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole number from 1000 to 9999, so it fits"
        )]
        Ok(Self {
            year: year as u16,
            sport,
            slug,
        })
    }

    /// The year in the address of a tournament that starts at `starts`: the year it starts
    /// as it is written in UTC, so that the same tournament is found at the same address
    /// wherever it was created from. Said here, once, since whatever finds which addresses
    /// are taken asks it too.
    #[must_use]
    pub fn year_of(starts: ReadOnlyDate) -> i64 {
        starts.utc_year()
    }

    /// The year it starts in.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// The sport it is played in.
    #[must_use]
    pub fn sport(&self) -> Sport {
        self.sport
    }

    /// The slug of its name.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        &self.slug
    }
}

impl FromStr for TournamentAddress {
    type Err = TournamentAddressError;

    /// The address written as `written`, as it was kept.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, or the first its sport or its slug breaks.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        WRITINGS
            .ensure_valid(&written.to_owned())
            .map_err(TournamentAddressError::Address)?;
        let mut parts = written.split('/');
        let (year, sport, slug) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        let year: f64 = year.parse().unwrap_or(f64::NAN);
        let sport = Sport::from_str(sport).map_err(TournamentAddressError::Sport)?;
        let slug = Slug::from_str(slug).map_err(TournamentAddressError::Slug)?;
        Self::new(year, sport, slug).map_err(TournamentAddressError::Address)
    }
}

impl fmt::Display for TournamentAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}/{}/{}",
            self.year,
            self.sport.code(),
            self.slug
        )
    }
}
