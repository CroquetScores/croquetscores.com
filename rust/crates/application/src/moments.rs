//! Moments moved by a length of time, which the application works out from when a request was asked
//! for and never from a clock, and moments as a request writes them.

use croquetscores_domain::read_only_date::{ReadOnlyDate, ReadOnlyDateError};

/// A minute, in milliseconds.
const A_MINUTE: i64 = 60 * 1000;

/// The moment `written` names, as a request writes one: in the web's standard form of a date, a
/// day alone, `2026-10-03`, which is its first moment, or a day and a time to the minute, the second
/// or any fraction of one, read to the millisecond, at `Z` or at an offset such as `+10:00`, with
/// its `T` and its `Z` in either case. It is read as the old site's language reads that form.
///
/// That language reads other forms as well, by guesses its engine makes and by the clock of the
/// server it runs on, for a time with no offset. A request does not mean whatever those make of it,
/// so they are refused, as a day that is not in its month is, rather than carried over into the
/// next, and as the hour 24 is, which that language reads as the next day's first moment: a request
/// names that moment by that day. A year is written in four digits, as a form's date is, so the
/// signed years of six that the standard also has for years beyond them are refused.
///
/// # Errors
///
/// `ReadOnlyDate.Unreadable` where it is not written in that form, or names a moment there is not.
pub fn moment_written(written: &str) -> Result<ReadOnlyDate, ReadOnlyDateError> {
    let unreadable = ReadOnlyDateError::Unreadable;
    // Every character of the form is one of ASCII's, so anything else is not it, and what follows
    // can cut the text anywhere.
    if !written.is_ascii() {
        return Err(unreadable);
    }
    let written = written.to_ascii_uppercase();
    let (day, rest) = (
        written.get(..10).ok_or(unreadable)?,
        written.get(10..).ok_or(unreadable)?,
    );
    if rest.is_empty() {
        return ReadOnlyDate::from_iso_string(&format!("{day}T00:00:00.000Z"));
    }
    let time_and_offset = rest.strip_prefix('T').ok_or(unreadable)?;
    let (time, offset) = match time_and_offset.strip_suffix('Z') {
        Some(time) => (time, 0),
        None => {
            // The offset is the last six characters, a sign and the hours and minutes it is
            // ahead of UTC, so that a time with none is not taken for one.
            let at = time_and_offset.len().checked_sub(6).ok_or(unreadable)?;
            let (time, offset) = time_and_offset.split_at(at);
            (time, offset_of(offset)?)
        }
    };
    let (minutes, seconds) = match time.len() {
        5 => (time, "00.000".to_owned()),
        8 => (&time[..5], format!("{}.000", &time[6..])),
        // A fraction to the millisecond, as the old site's language cuts it, and not rounded.
        _ => {
            let (whole, fraction) = time.split_once('.').ok_or(unreadable)?;
            if whole.len() != 8 || fraction.is_empty() {
                return Err(unreadable);
            }
            let millis: String = fraction.chars().chain("00".chars()).take(3).collect();
            if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(unreadable);
            }
            (&whole[..5], format!("{}.{millis}", &whole[6..]))
        }
    };
    if time.get(5..6).is_some_and(|colon| colon != ":") {
        return Err(unreadable);
    }
    // Written in the one form a moment is read from, which refuses a month, a day, an hour, a
    // minute or a second there is not.
    let at = ReadOnlyDate::from_iso_string(&format!("{day}T{minutes}:{seconds}Z"))?;
    ReadOnlyDate::from_millis(at.to_millis() - offset)
}

// How far ahead of UTC an offset such as `+10:00` or `-02:30` is, in milliseconds.
fn offset_of(written: &str) -> Result<i64, ReadOnlyDateError> {
    let unreadable = ReadOnlyDateError::Unreadable;
    let bytes = written.as_bytes();
    let sign = match bytes.first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return Err(unreadable),
    };
    if bytes.get(3) != Some(&b':') {
        return Err(unreadable);
    }
    // Two digits each, since the offset is six characters with its sign and colon, and digits
    // alone, since a number may otherwise be read with a sign of its own.
    let number = |text: &str| -> Result<i64, ReadOnlyDateError> {
        if text.bytes().all(|byte| byte.is_ascii_digit()) {
            text.parse().map_err(|_| unreadable)
        } else {
            Err(unreadable)
        }
    };
    let (hours, minutes) = (number(&written[1..3])?, number(&written[4..])?);
    if hours > 23 || minutes > 59 {
        return Err(unreadable);
    }
    Ok(sign * (hours * 60 + minutes) * A_MINUTE)
}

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
