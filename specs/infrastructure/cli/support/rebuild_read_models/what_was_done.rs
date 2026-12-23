//! The steps of `rebuild_read_models.feature`, in `cli/rebuild_read_models.steps.rs`: what was
//! done.

use cucumber::then;
use std::time::Duration;

use super::{Happened, RebuildScript, moment};

/// Checks the rebuild was never called.
///
/// # Panics
///
/// Where it was, or where a lock on what is kept has been poisoned by a panic while it was held.
#[then(expr = "no read model was rebuilt")]
fn none_rebuilt(world: &mut RebuildScript) {
    assert_eq!(world.record().calls, 0);
}

/// Checks the rebuild was called once.
///
/// # Panics
///
/// Where it was not called, or was called more than once, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(expr = "the read models were made again")]
fn made_again(world: &mut RebuildScript) {
    assert_eq!(world.record().calls, 1);
}

/// Checks database access was off as the read models began to be touched.
///
/// # Panics
///
/// Where it was on, or they were never touched, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[then(expr = "access was off while the read models were made again")]
fn off_while_made(world: &mut RebuildScript) {
    assert_eq!(world.record().access_was_off, Some(true));
}

/// Checks the site was expected back at `written` as the read models began to be touched.
///
/// # Panics
///
/// Where `written` is not a moment, the site was expected back at another moment or none, or where
/// a lock on what is kept has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access had been turned off expected back at {string}")]
fn had_been_turned_off_until(world: &mut RebuildScript, written: String) {
    assert_eq!(world.record().expected_back_at, Some(moment(&written)));
}

/// Checks the script waited a second before the read models began to be touched.
///
/// # Panics
///
/// Where it did not wait a second, or waited after they began, or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the script waited a second before the read models were made again")]
fn waited_first(world: &mut RebuildScript) {
    let waited = world.place_of(|each| *each == Happened::Waited(Duration::from_secs(1)));
    let began = world.place_of(|each| *each == Happened::Began);
    assert!(
        matches!((waited, began), (Some(waited), Some(began)) if waited < began),
        "It did not wait first."
    );
}

/// Checks the script said how many streams there are before the read models began to be touched.
///
/// # Panics
///
/// Where it did not say so, or said it after they began, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(expr = "the streams were said before the read models were made again")]
fn streams_said_first(world: &mut RebuildScript) {
    let streams = world.place_of(
        |each| matches!(each, Happened::Said { line, .. } if line.contains("in the event store")),
    );
    let began = world.place_of(|each| *each == Happened::Began);
    assert!(
        matches!((streams, began), (Some(streams), Some(began)) if streams < began),
        "The streams were not said first."
    );
}

/// Checks every update the script said was said while the read models were being made again.
///
/// # Panics
///
/// Where the rebuild never began or never ended, no update was said, or one was said before it
/// began or after it ended; or where a lock on what is kept has been poisoned by a panic while it
/// was held.
#[then(expr = "the updates were said while the read models were being made again")]
fn updates_while_made(world: &mut RebuildScript) {
    let began = world
        .place_of(|each| *each == Happened::Began)
        .expect("It began.");
    let ended = world
        .place_of(|each| *each == Happened::Ended)
        .expect("It ended.");
    let updates = world.updates_at();
    assert!(!updates.is_empty(), "There were no updates.");
    for (place, _) in updates {
        assert!(began < place && place < ended);
    }
}
