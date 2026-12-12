//! A moment as the features about counting, claiming and sessions write it: as the old site's tests
//! do, without the milliseconds. Not `accounts::moment`, which also takes a moment already written
//! with them, since these worlds have never been given one and sharing it would widen what their
//! features may say. Included by the worlds of those features.
use std::str::FromStr;

use croquetscores_domain::read_only_date::ReadOnlyDate;

/// The moment `written` says, as a feature writes it.
///
/// # Panics
///
/// Where `written` is not a moment.
pub fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}
