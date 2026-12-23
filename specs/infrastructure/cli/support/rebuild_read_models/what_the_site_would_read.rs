//! The steps of `rebuild_read_models.feature`, in `cli/rebuild_read_models.steps.rs`: what the site
//! would read.

use croquetscores_application::ports::database::database_access::DatabaseAccessState;
use cucumber::{World, then};

use super::{RebuildScript, moment};

/// Checks the site would find database access on after the script.
///
/// # Panics
///
/// Where database access has not been read, or is off.
#[then(expr = "database access is on")]
fn database_access_is_on(world: &mut RebuildScript) {
    assert_eq!(world.state(), &DatabaseAccessState::On);
}

/// Checks the site would find database access off after the script.
///
/// # Panics
///
/// Where database access has not been read, or is on.
#[then(expr = "database access is off")]
fn database_access_is_off(world: &mut RebuildScript) {
    assert!(world.state().is_off(), "Database access is on.");
}

/// Checks the site would find itself expected back at `written`.
///
/// # Panics
///
/// Where database access has not been read or is on, `written` is not a moment, or the site is
/// expected back at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access is expected back at {string}")]
pub(super) fn expected_back_at(world: &mut RebuildScript, written: String) {
    let DatabaseAccessState::Off {
        expected_back_at, ..
    } = world.state()
    else {
        panic!("Database access is on.");
    };
    assert_eq!(*expected_back_at, moment(&written));
}

// The first moment is the one it was turned off with, and is not a move.
/// Checks the site's expected return was first moved to `written`.
///
/// # Panics
///
/// Where `written` is not a moment, the return was never moved or was first moved elsewhere, or
/// where a lock on what is kept has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the expected return was first moved to {string}")]
fn first_moved_to(world: &mut RebuildScript, written: String) {
    let returns = world.record().returns.clone();
    assert_eq!(
        returns.get(1),
        Some(&moment(&written)),
        "It was expected back at {returns:?}."
    );
}

// Counted as the switch is asked, so that a move to where it already was is counted too.
/// Checks the script asked for the expected return to be moved `count` times.
///
/// # Panics
///
/// Where it asked another number of times, or where a lock on what is kept has been poisoned by a
/// panic while it was held.
#[then(regex = r"^the expected return was moved (\d+) times?$")]
fn moved_times(world: &mut RebuildScript, count: usize) {
    assert_eq!(world.record().moves_asked, count);
}

/// Checks the expected return was first moved when the rebuild said `done` streams were done.
///
/// # Panics
///
/// Where it was never moved, or was first moved at another count, or where a lock on what is kept
/// has been poisoned by a panic while it was held.
#[then(expr = "the expected return was first moved when {int} streams were done")]
fn first_moved_when(world: &mut RebuildScript, done: u64) {
    assert_eq!(world.record().first_moved_at_done, Some(done));
}

/// What the runner carries out of these steps: `cli/rebuild_read_models.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/rebuild_read_models.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. A
                // scenario's folder is taken away once it is over, whether it passed or not.
                let writer = RebuildScript::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(folder) = world.and_then(|world| world.folder.take()) {
                                let _ = std::fs::remove_dir_all(folder);
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
