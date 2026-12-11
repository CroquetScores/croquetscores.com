//! Which of a website's tournaments a reader asks to see: those in a country, in a region
//! of it, and for a sport, each of the three narrowing only where it was chosen.
//!
//! Held to what a tournament is held to when it is created, since a filter no tournament
//! could match is a mistake in whatever asked for it rather than a question whose answer
//! is nothing.

use std::fmt;
use std::str::FromStr;

use super::country::Country;
use super::region::Region;
use super::sport::{Sport, SportCode};
use super::sports::sports_offered;
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::value_objects::website::Website;
use crate::validation::{Code, ValidationError};

/// Every rule a filter can break, besides those of its sport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentFilterCode {
    /// A region was chosen with no country.
    RegionWithoutCountry,
    /// The country has no such region.
    RegionNotInCountry,
    /// The website does not offer the sport.
    SportNotOffered,
    /// A last day was chosen without a first.
    LastDayWithoutFirstDay,
    /// The first day is after the last.
    FirstDayAfterLastDay,
    /// A day was written that is not one.
    DayNotADay,
    /// A day is before any a tournament starts on.
    DayOutOfRange,
}

impl Code for TournamentFilterCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::RegionWithoutCountry => "TournamentFilter.RegionWithoutCountry",
            Self::RegionNotInCountry => "TournamentFilter.RegionNotInCountry",
            Self::SportNotOffered => "TournamentFilter.SportNotOffered",
            Self::LastDayWithoutFirstDay => "TournamentFilter.LastDayWithoutFirstDay",
            Self::FirstDayAfterLastDay => "TournamentFilter.FirstDayAfterLastDay",
            Self::DayNotADay => "TournamentFilter.DayNotADay",
            Self::DayOutOfRange => "TournamentFilter.DayOutOfRange",
        }
    }
}

/// Why a filter could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentFilterError {
    /// The filter is wrong.
    Filter(ValidationError<TournamentFilterCode>),
    /// Its sport is not one.
    Sport(ValidationError<SportCode>),
}

impl TournamentFilterError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Filter(refusal) => refusal.code().as_str(),
            Self::Sport(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for TournamentFilterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TournamentFilterError {}

/// What a reader chose: each of the three, or nothing where they chose none.
#[derive(Debug, Clone, Copy, Default)]
pub struct Chosen<'a> {
    /// The country.
    pub country: Option<&'a Country>,
    /// The region's code, taken as a region's code is.
    pub region: Option<&'a str>,
    /// The sport's code, exactly as it is written.
    pub sport: Option<&'a str>,
    /// The first day, written `2026-03-01`. Alone, every day from it on.
    pub first_day: Option<&'a str>,
    /// The last day, written `2026-03-31`. Chosen only with the first.
    pub last_day: Option<&'a str>,
}

fn refuse(code: TournamentFilterCode) -> TournamentFilterError {
    TournamentFilterError::Filter(ValidationError::of(code))
}

/// The first day of the years a tournament's address holds, the only ones it can start in.
pub const EARLIEST_DAY: &str = "1000-01-01";
/// The last day of those years, and the last a day written with four figures for its year can be.
pub const LATEST_DAY: &str = "9999-12-31";

// Read back from the date it makes, so that a day the calendar has not got, such as the
// thirtieth of February, is refused rather than carried over into March.
fn day_of(written: &str) -> Result<&str, TournamentFilterError> {
    let shape = written.len() == 10
        && written.bytes().enumerate().all(|(at, byte)| {
            if at == 4 || at == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
    if !shape || ReadOnlyDate::from_iso_string(&format!("{written}T00:00:00.000Z")).is_err() {
        return Err(refuse(TournamentFilterCode::DayNotADay));
    }
    // The years a tournament's address holds, the only ones it can start in. Before them is
    // a day the database does not have.
    if written >= EARLIEST_DAY {
        Ok(written)
    } else {
        Err(refuse(TournamentFilterCode::DayOutOfRange))
    }
}

/// Which of a website's tournaments a reader asks to see.
#[derive(Debug, Clone)]
pub struct TournamentFilter {
    country: Option<Country>,
    region: Option<Region>,
    sport: Option<Sport>,
    first_day: Option<String>,
    last_day: Option<String>,
}

impl TournamentFilter {
    /// The filter of what was `chosen` on `website`.
    ///
    /// # Errors
    ///
    /// The first rule it breaks.
    pub fn new(website: Website, chosen: &Chosen<'_>) -> Result<Self, TournamentFilterError> {
        let mut region = None;
        if let Some(code) = chosen.region {
            // A region is only a region of some country, and two countries can each have
            // one with the same code, so a code alone says nothing.
            let country = chosen
                .country
                .ok_or_else(|| refuse(TournamentFilterCode::RegionWithoutCountry))?;
            region = Some(
                country
                    .find_region(code)
                    .ok_or_else(|| refuse(TournamentFilterCode::RegionNotInCountry))?
                    .clone(),
            );
        }
        let mut sport = None;
        if let Some(code) = chosen.sport {
            let named = Sport::from_str(code).map_err(TournamentFilterError::Sport)?;
            if !sports_offered(website.site()).contains(&named) {
                return Err(refuse(TournamentFilterCode::SportNotOffered));
            }
            sport = Some(named);
        }
        // A first day alone is every day from it on, since a reader who says where to
        // begin and not where to end has asked for all there is from there. A last day
        // alone is refused: it is more likely a From forgotten than a wish for every
        // tournament there has ever been up to a day.
        if chosen.last_day.is_some() && chosen.first_day.is_none() {
            return Err(refuse(TournamentFilterCode::LastDayWithoutFirstDay));
        }
        let first_day = chosen.first_day.map(day_of).transpose()?;
        let last_day = chosen.last_day.map(day_of).transpose()?;
        // Written year first, so that comparing the words compares the days.
        if let (Some(first), Some(last)) = (first_day, last_day)
            && first > last
        {
            return Err(refuse(TournamentFilterCode::FirstDayAfterLastDay));
        }
        Ok(Self {
            country: chosen.country.cloned(),
            region,
            sport,
            first_day: first_day.map(str::to_owned),
            last_day: last_day.map(str::to_owned),
        })
    }

    /// The country filtered by, or nothing where none was chosen.
    #[must_use]
    pub fn country(&self) -> Option<&Country> {
        self.country.as_ref()
    }

    /// The region of that country filtered by, or nothing where none was.
    #[must_use]
    pub fn region(&self) -> Option<&Region> {
        self.region.as_ref()
    }

    /// The sport filtered by, or nothing where none was chosen.
    #[must_use]
    pub fn sport(&self) -> Option<Sport> {
        self.sport
    }

    /// The first day filtered by, or nothing where no days were chosen.
    #[must_use]
    pub fn first_day(&self) -> Option<&str> {
        self.first_day.as_deref()
    }

    /// The last day filtered by, or nothing where none was chosen, which with a first
    /// day is every day from it on.
    #[must_use]
    pub fn last_day(&self) -> Option<&str> {
        self.last_day.as_deref()
    }
}
