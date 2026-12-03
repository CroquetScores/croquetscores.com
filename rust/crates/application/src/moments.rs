//! Moments moved by a length of time, which the application works out from when a request was asked
//! for and never from a clock.

use croquetscores_domain::read_only_date::ReadOnlyDate;

/// An hour, in milliseconds.
pub const AN_HOUR: i64 = 60 * 60 * 1000;

/// The moment `milliseconds` after `moment`, or before it where they are fewer than none.
///
/// # Panics
///
/// Where the moment moved to is further from the start of 1970 than a moment can be, which no
/// length the application moves by comes near.
#[must_use]
pub fn shifted_by(moment: ReadOnlyDate, milliseconds: i64) -> ReadOnlyDate {
    ReadOnlyDate::from_millis(moment.to_millis() + milliseconds)
        .expect("a moment moved by a length the application uses")
}

/// A day, in milliseconds.
pub const A_DAY: i64 = 24 * AN_HOUR;
