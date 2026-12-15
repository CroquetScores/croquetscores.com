//! The readers of an event's fields, one for each way a field can be kept: a text, a list, a
//! moment, an account, a role, and so on. Each reads what the events kept were written with,
//! and refuses what they could not hold, so that an event is read back as what it was kept
//! as.

use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::accounts::account::AccountId;

/// A field that can be a value, can be `null`, or can be left out, which are
/// three different things in what was kept and stay three here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Maybe<T> {
    /// The key is not there.
    #[default]
    Absent,
    /// The key is there and says nothing.
    Null,
    /// The key is there and says this.
    Value(T),
}

impl<T> Maybe<T> {
    pub(crate) fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
}

impl<T: Serialize> Serialize for Maybe<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            // Absent is never written: the field is skipped before it gets here.
            Self::Absent | Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Maybe<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<T>::deserialize(deserializer).map(|said| said.map_or(Self::Null, Self::Value))
    }
}

/// Reads a field that is there, as the value it should be, and so refuses
/// `null`, which a plain `Option` would take for the field being left out. A
/// field that is not there is left to `default`.
pub(crate) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

pub(crate) const ROLES: &[&str] = &[
    "administrator",
    "ac-world-ranking-officer",
    "gc-world-ranking-officer",
];
pub(crate) const TIE_BREAKS: &[&str] =
    &["net-games-net-hoops-who-beat-who", "who-beat-who", "other"];
pub(crate) const DIRECTIONS: &[&str] = &["up", "down"];

/// Reads a text that has to be one of the words its kind of field knows,
/// and refuses any other.
pub(crate) fn one_of<'de, D: Deserializer<'de>>(
    deserializer: D,
    what: &str,
    known: &[&str],
) -> Result<String, D::Error> {
    let written = String::deserialize(deserializer)?;
    if known.contains(&written.as_str()) {
        Ok(written)
    } else {
        Err(D::Error::custom(format!("{written:?} is not {what}")))
    }
}

pub(crate) fn role<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    one_of(deserializer, "a role", ROLES)
}

pub(crate) fn tie_break<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    one_of(deserializer, "a tie break", TIE_BREAKS)
}

pub(crate) fn direction<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    one_of(deserializer, "a direction", DIRECTIONS)
}

/// Reads who caused an event, which is an account, and refuses any other.
pub(crate) fn account<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let written = String::deserialize(deserializer)?;
    // The id is read to be checked and the writing is kept as it was: an event
    // is written back as the text it was kept as.
    match AccountId::from_str(&written) {
        Ok(_) => Ok(written),
        Err(_) => Err(D::Error::custom(format!("{written:?} is not an account"))),
    }
}

/// Reads who caused an event of a kind that can be caused by no account: an account where it is
/// there, refusing `null` and anything else, as `account` does. A field that is not there is left
/// to `default`, and is no account.
pub(crate) fn present_account<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    account(deserializer).map(Some)
}

pub(crate) fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// A moment, in UTC to the millisecond, such as `2026-09-17T09:00:00.000Z`.
// Every one kept is written so, and nothing was ever kept in another form, so
// another form is not an event of the site's.
pub(crate) fn is_moment(written: &str) -> bool {
    let bytes = written.as_bytes();
    if bytes.len() != 24 {
        return false;
    }
    let separators = [
        (4, b'-'),
        (7, b'-'),
        (10, b'T'),
        (13, b':'),
        (16, b':'),
        (19, b'.'),
        (23, b'Z'),
    ];
    if separators.iter().any(|&(at, byte)| bytes[at] != byte) {
        return false;
    }
    let digits = |from: usize, to: usize| -> Option<u32> {
        let part = &written[from..to];
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second), Some(_)) = (
        digits(0, 4),
        digits(5, 7),
        digits(8, 10),
        digits(11, 13),
        digits(14, 16),
        digits(17, 19),
        digits(20, 23),
    ) else {
        return false;
    };
    (1..=12).contains(&month)
        && (1..=days_in(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60
}

/// Reads when an event happened.
pub(crate) fn moment<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let written = String::deserialize(deserializer)?;
    if is_moment(&written) {
        Ok(written)
    } else {
        Err(D::Error::custom(format!("{written:?} is not a moment")))
    }
}
