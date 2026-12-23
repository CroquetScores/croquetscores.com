//! The steps of `rebuild_read_models.feature`, in `cli/rebuild_read_models.steps.rs`: running it,
//! and how it ended.

use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_infrastructure::cli::Exit;
use croquetscores_infrastructure::cli::rebuild_read_models::run_rebuild_read_models;
use cucumber::{then, when};
use std::sync::Arc;

use super::{AsGiven, Clocked, RebuildScript, TakesAsLongAsSaid};

// The words are split where the command line would split them.
/// Runs the rebuild script with the arguments `given` says, then reads database access as the site
/// would.
///
/// # Panics
///
/// Where there is no database access file yet, the switch could not be changed, or a lock on the
/// clock or on what is kept has been poisoned by a panic while it was held, as the script's
/// collaborators say; or where the scenario has somebody turn database access on part of the way
/// through and the file cannot be removed.
#[when(expr = "the rebuild script is run with {string}")]
async fn run_with(world: &mut RebuildScript, given: String) {
    let args: Vec<String> = given.split_whitespace().map(str::to_owned).collect();
    let access = AsGiven {
        writer: world.writer(),
        kept: Arc::clone(&world.kept),
        return_fails: world.to_be.return_fails,
        on_fails: world.to_be.on_fails,
    };
    let rebuilding = TakesAsLongAsSaid {
        to_be: world.to_be.clone(),
        writer: world.writer(),
        moment: Arc::clone(&world.moment),
        kept: Arc::clone(&world.kept),
    };
    let clocked = Clocked {
        moment: Arc::clone(&world.moment),
        kept: Arc::clone(&world.kept),
    };
    world.exit = Some(
        run_rebuild_read_models(&args, &access, &rebuilding, &clocked)
            .await
            .expect("The switch could not be changed."),
    );
    // What the site would find, so that "database access is on" is about the file the script left.
    let reader = Arc::clone(world.reader.as_ref().expect("a reader"));
    world.state = Some(reader.current().await);
}

/// Checks the script ended in success.
///
/// # Panics
///
/// Where the script has not been run, or it ended in failure; or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the rebuild script exits with success")]
fn exits_with_success(world: &mut RebuildScript) {
    assert_eq!(world.exit(), Exit::Success, "{}", world.all_said());
}

/// Checks the script ended in failure.
///
/// # Panics
///
/// Where the script has not been run, or it ended in success; or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the rebuild script exits with failure")]
fn exits_with_failure(world: &mut RebuildScript) {
    assert_eq!(world.exit(), Exit::Failure, "{}", world.all_said());
}
