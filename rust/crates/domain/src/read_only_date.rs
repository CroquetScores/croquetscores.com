//! A moment that cannot be moved once it is known.
//!
//! The old site's date can be set to another time by anything holding it, so it
//! has a class that holds the moment where nothing can reach it. Nothing outside
//! can move a value that is handed about by copying, so this is the moment and
//! nothing more: a count of milliseconds since the start of 1970 in UTC.
//!
//! It is written in UTC and to the millisecond, as `2026-09-17T09:00:00.000Z`, so
//! the same moment is written the same way wherever it was made and whatever the
//! machine's clock is set to. What it writes is read by the old site after a
//! rollback, so it is written as the old site's date writes it: four digits for a
//! year from 0 to 9999, and a sign and six for any other.

use std::fmt;

use serde::{Serialize, Serializer};

// The most milliseconds from the start of 1970 that the old site's date holds,
// either way: 100,000,000 days. One more is not a moment at all.
const MOST_MILLISECONDS: i64 = 8_640_000_000_000_000;

const MILLISECONDS_IN_A_DAY: i64 = 86_400_000;

/// Why a count of milliseconds is not a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOnlyDateError {
    /// It is further from the start of 1970 than a moment can be.
    Unreadable,
}

impl ReadOnlyDateError {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "ReadOnlyDate.Unreadable",
        }
    }
}

impl fmt::Display for ReadOnlyDateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ReadOnlyDateError {}

/// A moment.
// Ordered as the moments happened: the one field is the count, and a count before
// the start of 1970 is negative, so the earlier is the lesser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadOnlyDate {
    milliseconds: i64,
}

impl ReadOnlyDate {
    /// The moment `milliseconds` after the start of 1970 in UTC, or before it
    /// where the count is negative.
    ///
    /// # Errors
    ///
    /// `ReadOnlyDate.Unreadable` where it is more than 8,640,000,000,000,000 away,
    /// which the old site's date cannot hold either, since a moment nobody can say
    /// is not a moment.
    pub fn from_millis(milliseconds: i64) -> Result<Self, ReadOnlyDateError> {
        if milliseconds.unsigned_abs() > MOST_MILLISECONDS.unsigned_abs() {
            Err(ReadOnlyDateError::Unreadable)
        } else {
            Ok(Self { milliseconds })
        }
    }

    /// The moment as a count of milliseconds since the start of 1970.
    #[must_use]
    pub fn to_millis(self) -> i64 {
        self.milliseconds
    }

    /// The moment written in UTC, as `2026-09-17T09:00:00.000Z`.
    #[must_use]
    pub fn to_iso_string(self) -> String {
        let days = self.milliseconds.div_euclid(MILLISECONDS_IN_A_DAY);
        let of_the_day = self.milliseconds.rem_euclid(MILLISECONDS_IN_A_DAY);
        let (year, month, day) = civil_from_days(days);
        let (hour, minute, second, millisecond) = (
            of_the_day / 3_600_000,
            of_the_day / 60_000 % 60,
            of_the_day / 1000 % 60,
            of_the_day % 1000,
        );
        let year = match year {
            0..=9999 => format!("{year:04}"),
            10_000.. => format!("+{year:06}"),
            _ => format!("-{:06}", year.unsigned_abs()),
        };
        format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z")
    }
}

// The year, month and day of a count of days since the start of 1970, in the
// calendar that runs on in both directions (Howard Hinnant's civil_from_days). It
// works from a March year, so that the leap day is the last day of it.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

impl fmt::Display for ReadOnlyDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_iso_string())
    }
}

// Written as data it is the moment in UTC, as the old site's date is, and not
// the count it is held as.
impl Serialize for ReadOnlyDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_iso_string())
    }
}
