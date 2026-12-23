//! The steps of `restore.feature`, in `cli/restore.steps.rs`: how it went.

use croquetscores_infrastructure::cli::Exit;
use cucumber::then;
use url::Url;

use super::Restore;

/// Checks the restore ended in success.
///
/// # Panics
///
/// Where the restore was not run, or ended in failure; or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the restore exits with success")]
fn the_restore_exits_with_success(world: &mut Restore) {
    assert_eq!(world.exit(), Exit::Success, "It said: {}", world.said());
}

/// Checks the restore ended in failure.
///
/// # Panics
///
/// Where the restore was not run, or ended in success.
#[then(expr = "the restore exits with failure")]
fn the_restore_exits_with_failure(world: &mut Restore) {
    assert_eq!(world.exit(), Exit::Failure);
}

/// Checks the script said the database was made and the file restored into it.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the database was made")]
fn the_restore_says_the_database_was_made(world: &mut Restore) {
    world.says("was made, and the file was restored into it");
}

/// Checks the script said the read models are still to be made.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the read models are still to be made")]
fn the_restore_says_the_read_models_are_still_to_be_made(world: &mut Restore) {
    world.says("The read models are still to be made");
}

/// Checks the script said the database is already there.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the database is already there")]
fn the_restore_says_the_database_is_already_there(world: &mut Restore) {
    world.says("is already there");
}

/// Checks the script said `words`.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the restore says {string}")]
fn the_restore_says(world: &mut Restore, words: String) {
    world.says(&words);
}

/// Checks the restore was run, and the script did not say `words`.
///
/// # Panics
///
/// Where the restore was not run, or the script said `words`; or where a lock on what was said has
/// been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the restore does not say {string}")]
fn the_restore_does_not_say(world: &mut Restore, words: String) {
    let (_, said) = (world.exit(), world.said());
    assert!(!said.contains(&words), "It said: {said}");
}

/// Checks the script said the database it made was dropped.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the database it made was dropped")]
fn the_restore_says_the_database_was_dropped(world: &mut Restore) {
    world.says("it made was dropped");
}

/// Checks the script said how it is run.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says how it is run")]
fn the_restore_says_how_it_is_run(world: &mut Restore) {
    world.says("Usage: db:restore");
}

/// Checks the script said the file is not there.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the file is not there")]
fn the_restore_says_the_file_is_not_there(world: &mut Restore) {
    world.says("The file is not there");
}

/// Checks the script said the name is not one it will make.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the name is not one it will make")]
fn the_restore_says_the_name_is_not_one(world: &mut Restore) {
    world.says("The name is not one it will make");
}

/// Checks the script said the database server is not named.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the server is not named")]
fn the_restore_says_the_server_is_not_named(world: &mut Restore) {
    world.says("The database server is not named");
}

/// Checks the script said neither the scenario's address nor its server's host.
///
/// # Panics
///
/// Where the script said either, or where a lock on what was said has been poisoned by a panic
/// while it was held. Never otherwise in practice: the scenario's address is one `Url` reads, with
/// a host.
#[then(expr = "the restore does not say where the server is")]
fn the_restore_does_not_say_where_the_server_is(world: &mut Restore) {
    let (said, address) = (world.said(), world.database().url());
    let host = Url::parse(&address).expect("the scenario's address");
    let host = host.host_str().expect("the server's host");
    assert!(!said.contains(&address) && !said.contains(host));
}

/// Checks the script said why it failed, and not that it timed out waiting for a connection.
///
/// # Panics
///
/// Where it did not say why, or said it timed out; or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the restore does not say it waited for a connection")]
fn the_restore_does_not_say_it_waited(world: &mut Restore) {
    let said = world.said();
    assert!(
        said.contains("Why: ") && !said.contains("timed out"),
        "It said: {said}"
    );
}
