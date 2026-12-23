//! How many emails an account, or an address, is sent an hour by what anybody can ask for, such as
//! registering. Somebody who registers an address over and over sends its owner an email each time,
//! and nothing about the answer may say when that stops, so it stops at a few an hour.

use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;
use crate::moments::{AN_HOUR, shifted_by};
use crate::ports::email::emails_written::{EmailsWritten, WrittenTo};

/// The most emails an inbox is sent an hour.
pub const EMAILS_AN_HOUR: u64 = 3;

/// Whether `whom` has been written to as often as it may be in the hour before `now`.
///
/// # Errors
///
/// The record's own failure.
///
/// # Panics
///
/// Where an hour before `now` is earlier than a moment can be, as `shifted_by` says.
pub async fn inbox_is_full(
    written: &dyn EmailsWritten,
    whom: &WrittenTo,
    now: ReadOnlyDate,
) -> Result<bool, Failure> {
    Ok(written.count_since(whom, shifted_by(now, -AN_HOUR)).await? >= EMAILS_AN_HOUR)
}

/// Whether `whoms` between them have been written to as often as one inbox may be in the hour
/// before `now`: what counts emails sent to one inbox under more than one name, as an address is
/// counted by its keyed hash before it has an account and by the account after.
///
/// # Errors
///
/// The record's own failure.
///
/// # Panics
///
/// Where an hour before `now` is earlier than a moment can be, as `shifted_by` says.
pub async fn inboxes_are_full(
    written: &dyn EmailsWritten,
    whoms: &[&WrittenTo],
    now: ReadOnlyDate,
) -> Result<bool, Failure> {
    let since = shifted_by(now, -AN_HOUR);
    let mut count = 0;
    for whom in whoms {
        count += written.count_since(whom, since).await?;
    }
    Ok(count >= EMAILS_AN_HOUR)
}
