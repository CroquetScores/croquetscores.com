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
use std::str::FromStr;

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

    /// The year the moment falls in, as it is written in UTC, which is negative before the
    /// year 1 in the old site's way of counting years, where 0 is the year before 1.
    #[must_use]
    pub fn utc_year(self) -> i64 {
        civil_from_days(self.milliseconds.div_euclid(MILLISECONDS_IN_A_DAY)).0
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

// The count of days since the start of 1970 of a year, month and day of the calendar that
// runs on in both directions, which is `civil_from_days` the other way round. A month or a
// day that is not there is carried over, and is caught by whoever reads what it was written as.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let march_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * march_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

impl fmt::Display for ReadOnlyDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_iso_string())
    }
}

impl FromStr for ReadOnlyDate {
    type Err = ReadOnlyDateError;

    /// The moment written as `written`, which has to be the form it is written in,
    /// `2026-09-17T09:00:00.000Z`, and no other: four digits for a year from 0 to 9999,
    /// and a sign and six for any other. The old site reads any text its language can make
    /// a date of, and nothing was ever kept in another form (every event kept in production was read in this form when this was written), so another form is not a
    /// moment of the site's.
    ///
    /// # Errors
    ///
    /// `ReadOnlyDate.Unreadable` where it is not written as a moment is, or is further out
    /// than a moment can be.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        let unreadable = || ReadOnlyDateError::Unreadable;
        let (year, rest) = match written.as_bytes().first() {
            Some(b'+' | b'-') => (written.get(..7).ok_or_else(unreadable)?, &written[7..]),
            _ => (
                written.get(..4).ok_or_else(unreadable)?,
                &written[4.min(written.len())..],
            ),
        };
        let digits = |text: &str| -> Result<i64, ReadOnlyDateError> {
            if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(ReadOnlyDateError::Unreadable);
            }
            text.parse().map_err(|_| ReadOnlyDateError::Unreadable)
        };
        let sign = if year.starts_with('-') { -1 } else { 1 };
        let year = sign * digits(year.trim_start_matches(['+', '-']))?;
        let [
            dash,
            month,
            dash_again,
            day,
            t,
            hour,
            colon,
            minute,
            colon_again,
            second,
            dot,
            milli,
            z,
        ] = [
            (0, 1),
            (1, 3),
            (3, 4),
            (4, 6),
            (6, 7),
            (7, 9),
            (9, 10),
            (10, 12),
            (12, 13),
            (13, 15),
            (15, 16),
            (16, 19),
            (19, 20),
        ]
        .map(|(from, to)| rest.get(from..to));
        let (Some("-"), Some("-"), Some("T"), Some(":"), Some(":"), Some("."), Some("Z")) =
            (dash, dash_again, t, colon, colon_again, dot, z)
        else {
            return Err(unreadable());
        };
        if rest.len() != 20 {
            return Err(unreadable());
        }
        let field = |text: Option<&str>| digits(text.ok_or_else(unreadable)?);
        let days = days_from_civil(year, field(month)?, field(day)?);
        let milliseconds = days * MILLISECONDS_IN_A_DAY
            + field(hour)? * 3_600_000
            + field(minute)? * 60_000
            + field(second)? * 1000
            + field(milli)?;
        let date = Self::from_millis(milliseconds)?;
        // Said again and compared: a day that is not there, an hour of 24 and the like
        // are carried over into the next day by the sum above, and are not what was
        // written, so what is read is only what is written exactly this way.
        if date.to_iso_string() == written {
            Ok(date)
        } else {
            Err(unreadable())
        }
    }
}

// Written as data it is the moment in UTC, as the old site's date is, and not
// the count it is held as.
impl Serialize for ReadOnlyDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_iso_string())
    }
}
