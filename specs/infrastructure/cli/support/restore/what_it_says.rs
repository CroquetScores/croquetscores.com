//! The steps of `restore.feature`, in `cli/restore.steps.rs`: what it says as it goes.

use cucumber::{World, then};
use sqlx::AssertSqlSafe;

use super::Restore;

/// What the script says once it has made the website's tables.
const TABLES_MADE: &str = "The website's tables were made";

/// What the script says once it has created the database `name`.
fn created(name: &str) -> String {
    format!("Database '{name}' was created")
}

/// Checks the script said it created the database of the name given.
///
/// # Panics
///
/// Where no name was given, or the script did not say so; or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the restore says the database was created")]
fn the_restore_says_the_database_was_created(world: &mut Restore) {
    world.says(&created(world.name()));
}

/// Checks the script said the website's tables were made.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[then(expr = "the restore says the tables were made")]
fn the_restore_says_the_tables_were_made(world: &mut Restore) {
    world.says(TABLES_MADE);
}

/// Checks the restore was run, and the script did not say it created a database.
///
/// # Panics
///
/// Where the restore was not run, or the script said so; or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the restore does not say the database was created")]
fn the_restore_does_not_say_the_database_was_created(world: &mut Restore) {
    let _ = world.exit();
    assert!(!world.said().contains("was created"));
}

/// Checks the script said it is importing `name`.
///
/// # Panics
///
/// Where the script did not say so, or where a lock on what was said has been poisoned by a panic
/// while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the restore says it is importing {string}")]
fn the_restore_says_it_is_importing(world: &mut Restore, name: String) {
    world.says(&format!("Importing '{name}'..."));
}

/// Checks the restore was run, and the script did not say it is importing a file.
///
/// # Panics
///
/// Where the restore was not run, or the script said so; or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the restore does not say it is importing a file")]
fn the_restore_does_not_say_it_is_importing(world: &mut Restore) {
    let _ = world.exit();
    assert!(!world.said().contains("Importing"));
}

/// Checks the restore was run, and the script did not say the folder the file is in.
///
/// # Panics
///
/// Where the restore was not run, no folder was made, or the script said the folder; or where a
/// lock on what was said has been poisoned by a panic while it was held.
#[then(expr = "the restore does not say the folder the file is in")]
fn the_restore_does_not_say_the_folder(world: &mut Restore) {
    let _ = world.exit();
    let folder = world.folder.as_ref().expect("No folder was made.");
    let said = world.said();
    assert!(
        !said.contains(&*folder.to_string_lossy()),
        "It said: {said}"
    );
}

/// Checks the script had said it created the database before `pg_restore` was asked.
///
/// # Panics
///
/// Where `pg_restore` was never asked, no name was given, or it had not been said by then; or where
/// a lock on what was said has been poisoned by a panic while it was held.
#[then(expr = "the database was said to be created before pg_restore was asked")]
fn the_database_was_said_to_be_created_first(world: &mut Restore) {
    let said = world.said_when_restored();
    assert!(said.contains(&created(world.name())));
}

/// Checks the script had said the tables were made before `pg_restore` was asked.
///
/// # Panics
///
/// Where `pg_restore` was never asked, or it had not been said by then; or where a lock on what was
/// said has been poisoned by a panic while it was held.
#[then(expr = "the tables were said to be made before pg_restore was asked")]
fn the_tables_were_said_to_be_made_first(world: &mut Restore) {
    let said = world.said_when_restored();
    assert!(said.iter().any(|line| line == TABLES_MADE));
}

/// Checks the script had said it was importing the file before `pg_restore` was asked.
///
/// # Panics
///
/// Where `pg_restore` was never asked, or it had not been said by then; or where a lock on what was
/// said has been poisoned by a panic while it was held.
#[then(expr = "the file was said to be imported before pg_restore was asked")]
fn the_file_was_said_to_be_imported_first(world: &mut Restore) {
    let said = world.said_when_restored();
    assert!(said.iter().any(|line| line.starts_with("Importing '")));
}

/// What the runner carries out of these steps: `cli/restore.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/restore.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, as making and dropping databases is mostly waiting on the disk. The
                // databases a scenario may have made, its own, and its folder are removed once it
                // is over, whether it passed or not. Only names made here from the scenario's own
                // database's, which no database that was not made here has.
                let writer = Restore::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            let Some(world) = world else { return };
                            if let Some(folder) = world.folder.take() {
                                let _ = std::fs::remove_dir_all(folder);
                            }
                            let Some(database) = world.database.take() else {
                                return;
                            };
                            for name in &world.made {
                                let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                                    "drop database if exists \"{name}\" with (force)"
                                )))
                                .execute(&database.pool())
                                .await;
                            }
                            database.discard().await;
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
