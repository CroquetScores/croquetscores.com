//! The clock the features about database access share, under a name of its own, since the web
//! tier's steps call a clock of theirs `scenario_clock` (`layers.feature`): a moment written
//! without its milliseconds, and the moment a scenario starts at where it names none. Included by
//! the steps of `database_access_cli.feature` and `file_database_access.feature`.
use std::str::FromStr;
use std::sync::Mutex;

use croquetscores_domain::read_only_date::ReadOnlyDate;

/// The moment a scenario starts at, where it names none.
const STARTS_AT: &str = "2026-10-13T10:00:00.000Z";

/// The features write a moment without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one.
pub fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}

/// The moment the scenario has named, or the one it starts at.
///
/// # Panics
///
/// Where a lock on the moment has been poisoned by a panic while it was held.
pub fn now_of(moment: &Mutex<Option<ReadOnlyDate>>) -> ReadOnlyDate {
    moment
        .lock()
        .expect("the moment")
        .unwrap_or_else(|| ReadOnlyDate::from_str(STARTS_AT).expect("a moment"))
}
