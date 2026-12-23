//! The steps of `rebuild_read_models.feature`, in `cli/rebuild_read_models.steps.rs`: the scene.

use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_infrastructure::database::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use cucumber::given;
use std::sync::Arc;

use super::{RebuildScript, moment, now_of};

/// Makes a folder of the scenario's own for the database access file, with a switch that reads it
/// as the site does and another that the script writes with.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder.
#[given(expr = "a database access file that does not exist")]
fn a_file_that_does_not_exist(world: &mut RebuildScript) {
    let folder = std::env::temp_dir().join(format!("rebuild-read-models-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let options = FileDatabaseAccessOptions {
        path: folder.join(".database-access"),
        now: {
            let moment = Arc::clone(&world.moment);
            Arc::new(move || now_of(&moment))
        },
        // A file the script wrote is never one that cannot be read, so no fault is looked for.
        log: Arc::new(|_| {}),
        read_file: None,
    };
    world.reader = Some(Arc::new(FileDatabaseAccess::new(options.clone())));
    world.writer = Some(Arc::new(FileDatabaseAccess::new(options)));
    world.folder = Some(folder);
}

/// Sets the scenario's clock to `written`.
///
/// # Panics
///
/// Where `written` is not a moment, or a lock on the clock has been poisoned by a panic while it
/// was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut RebuildScript, written: String) {
    *world.moment.lock().expect("the moment") = moment(&written);
}

/// Turns database access off for `minutes` minutes from now.
///
/// # Panics
///
/// Where there is no database access file yet, the file cannot be written, or a lock on the clock
/// has been poisoned by a panic while it was held.
#[given(expr = "database access is turned off for {int} minutes")]
async fn turned_off(world: &mut RebuildScript, minutes: u32) {
    world
        .writer()
        .turn_off(f64::from(minutes), world.now(), None)
        .await
        .expect("Database access was not turned off.");
}

/// Has the rebuild take `amount` of `unit`, over `streams` streams where the step says how many.
///
/// # Panics
///
/// Where the number of streams is more than a `u64` holds, which no scenario says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the rebuild takes (\d+) (minutes|seconds|milliseconds)(?: over (\d+) streams?)?$"
)]
fn the_rebuild_takes(world: &mut RebuildScript, amount: f64, unit: String, streams: String) {
    world.to_be.takes = amount
        * match unit.as_str() {
            "minutes" => 60_000.0,
            "seconds" => 1000.0,
            _ => 1.0,
        };
    if !streams.is_empty() {
        world.to_be.streams = streams.parse().expect("a number of streams");
    }
}

/// Has counting the streams take `seconds` seconds before the rebuild says how many there are.
///
/// # Panics
///
/// Never in practice: only where `seconds` is more than an `i64` of milliseconds can hold, which no
/// scenario says.
#[given(expr = "counting the streams takes {int} seconds")]
fn counting_takes(world: &mut RebuildScript, seconds: i64) {
    world.to_be.counting = seconds * 1000;
}

#[given(expr = "somebody turns database access on during the rebuild")]
pub(super) fn somebody_turns_it_on(world: &mut RebuildScript) {
    world.to_be.somebody_turns_it_on = true;
}

#[given(expr = "writing the expected return fails")]
fn writing_the_return_fails(world: &mut RebuildScript) {
    world.to_be.return_fails = true;
}

#[given(expr = "turning access on fails")]
fn turning_on_fails(world: &mut RebuildScript) {
    world.to_be.on_fails = true;
}

#[given(expr = "the rebuild fails")]
fn the_rebuild_fails(world: &mut RebuildScript) {
    world.to_be.fails = true;
}

#[given(regex = r"^each stream holds (\d+) events?$")]
fn each_stream_holds(world: &mut RebuildScript, events: u64) {
    world.to_be.each_holds = events;
}

#[given(regex = r"^the first (\d+) streams hold (\d+) events? each$")]
fn the_first_hold(world: &mut RebuildScript, streams: u64, events: u64) {
    world.to_be.first_hold = Some((streams, events));
}

#[given(regex = r"^the first (\d+) streams take (\d+) minutes?$")]
fn the_first_take(world: &mut RebuildScript, streams: u64, minutes: f64) {
    world.to_be.first_take = Some((streams, minutes * 60_000.0));
}
