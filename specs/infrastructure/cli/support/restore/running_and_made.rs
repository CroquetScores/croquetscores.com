//! The steps of `restore.feature`, in `cli/restore.steps.rs`: running it, and what was made.

use cucumber::{given, then, when};

use super::Restore;

/// Runs the restore with the name and the file given.
///
/// # Panics
///
/// As `Restore::run` does: where a lock the script keeps has been poisoned by a panic while it was
/// held, or where the database `pg_restore` is asked of cannot be reached or asked what tables it
/// has.
#[given(expr = "the restore is run")]
#[when(expr = "the restore is run")]
async fn the_restore_is_run(world: &mut Restore) {
    world.run(false).await;
}

/// Runs the restore with the name and the file given, and a third argument.
///
/// # Panics
///
/// As `Restore::run` does: where a lock the script keeps has been poisoned by a panic while it was
/// held, or where the database `pg_restore` is asked of cannot be reached or asked what tables it
/// has.
#[when(expr = "the restore is run with a third argument")]
async fn the_restore_is_run_with_a_third_argument(world: &mut Restore) {
    world.run(true).await;
}

/// Checks the database of the name given is on the server.
///
/// # Panics
///
/// Where no name was given, the server cannot be asked what databases it has, or the database is
/// not there.
#[then(expr = "the restored database is there")]
async fn the_restored_database_is_there(world: &mut Restore) {
    assert!(world.is_there().await);
}

/// Checks the restore was run, and the database of the name given is not on the server.
///
/// # Panics
///
/// Where the restore was not run, no name was given, the server cannot be asked what databases it
/// has, or the database is there.
#[then(expr = "the restored database is not there")]
async fn the_restored_database_is_not_there(world: &mut Restore) {
    // Made sure of first, that the restore was run at all.
    let _ = world.exit();
    assert!(!world.is_there().await);
}

/// Checks the database of the name given has none of the website's tables.
///
/// # Panics
///
/// Where no name was given, the database cannot be reached or asked what tables it has, or it has
/// one of them.
#[then(expr = "the database has none of the website's tables")]
async fn the_database_has_none_of_the_websites_tables(world: &mut Restore) {
    assert_eq!(world.tables().await, Vec::<String>::new());
}

/// Checks the database of the name given has the table `table`.
///
/// # Panics
///
/// Where no name was given, the database cannot be reached or asked what tables it has, or it does
/// not have `table`.
#[then(expr = "the database has the table {string}")]
async fn the_database_has_the_table(world: &mut Restore, table: String) {
    let tables = world.tables().await;
    assert!(tables.contains(&table), "It has: {tables:?}");
}

/// Checks the database had the table `table` when `pg_restore` was asked to begin.
///
/// # Panics
///
/// Where `pg_restore` was never asked, the database did not have `table` then, or where a lock on
/// the tables has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the database had the table {string} when pg_restore was asked")]
fn the_database_had_the_table_when_restored(world: &mut Restore, table: String) {
    let tables = world
        .script
        .tables_when_restored
        .lock()
        .expect("the tables")
        .clone()
        .expect("pg_restore was never asked.");
    assert!(tables.contains(&table), "It had: {tables:?}");
}

/// Checks `pg_restore` was asked once, to restore the dump file into the database of the name
/// given.
///
/// # Panics
///
/// Where `pg_restore` was not asked exactly once, no dump file was made, no name was given, or it
/// was asked of another file or database; or where a lock on the calls has been poisoned by a panic
/// while it was held.
#[expect(
    clippy::manual_assert_eq,
    reason = "assert_eq! would print the addresses, which hold the database's password"
)]
#[then(expr = "the file was restored into the database")]
fn the_file_was_restored_into_the_database(world: &mut Restore) {
    let called = world.called();
    let file = world.file.as_ref().expect("No dump file was made.");
    assert_eq!(called.file, file.to_string_lossy());
    assert!(called.address == world.address_of(world.name()));
}

/// Checks the file was restored by `program`: the `pg_restore` beside the `pg_dump` the settings
/// name, or `pg_restore` by its name where they name none.
///
/// # Panics
///
/// Where `pg_restore` was not asked exactly once, or it was asked of another program; or where a
/// lock on the calls has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the file was restored by "(.*)"$"#)]
fn the_file_was_restored_by(world: &mut Restore, program: String) {
    // The settings name pg_dump, and where pg_restore is follows from that; none named leaves it
    // to the computer to find pg_restore by its name.
    let named = world.called().program;
    assert_eq!(named.as_deref().unwrap_or("pg_restore"), program);
}

/// Checks the restore was run, and `pg_restore` was not asked.
///
/// # Panics
///
/// Where the restore was not run, or `pg_restore` was asked; or where a lock on the calls has been
/// poisoned by a panic while it was held.
#[then(expr = "pg_restore was not run")]
fn pg_restore_was_not_run(world: &mut Restore) {
    let _ = world.exit();
    assert!(world.script.calls.lock().expect("the calls").is_empty());
}
