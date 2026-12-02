//! How many emails an account, or an address, is sent an hour by what anybody can ask for, such as
//! registering. Somebody who registers an address over and over sends its owner an email each time,
//! and nothing about the answer may say when that stops, so it stops at a few an hour.

use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::emails_written::{EmailsWritten, WrittenTo};
use crate::failure::Failure;
use crate::moments::{AN_HOUR, shifted_by};

/// The most emails an inbox is sent an hour.
pub const EMAILS_AN_HOUR: u64 = 3;

/// Whether `whom` has been written to as often as it may be in the hour before `now`.
///
/// # Errors
///
/// The record's own failure.
pub async fn inbox_is_full(
    written: &dyn EmailsWritten,
    whom: &WrittenTo,
    now: ReadOnlyDate,
) -> Result<bool, Failure> {
    Ok(written.count_since(whom, shifted_by(now, -AN_HOUR)).await? >= EMAILS_AN_HOUR)
}
