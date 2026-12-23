//! The steps of `restore.feature`, in `cli/restore.steps.rs`: what the migrations do, and what
//! `pg_restore` does.

use cucumber::given;

use super::Restore;

/// A folder of the scenario's own in place of the website's migrations, with one migration, named
/// as the website's first is, that fails with `why` for Postgres's reason. Raised by Postgres
/// itself, so that what reaches the script is what a migration that failed hands back.
///
/// # Panics
///
/// Where no dump file was made, whose folder the migration is written in; where `why` holds a
/// quotation mark; where the folder or the migration cannot be written; or where a lock on the
/// migrations has been poisoned by a panic while it was held.
fn tables_cannot_be_made(world: &Restore, why: &str) {
    let folder = world.folder.as_ref().expect("No dump file was made.");
    let migrations = folder.join("migrations");
    std::fs::create_dir_all(&migrations).expect("a folder for the migrations");
    // Written into the statement as it is, so it may hold no quotation mark to be doubled.
    assert!(
        !why.contains('\''),
        "The reason has a quotation mark in it."
    );
    std::fs::write(
        migrations.join("0001-initial.sql"),
        format!("do $$ begin raise exception '{why}'; end $$;"),
    )
    .expect("the migration written");
    *world.script.migrations.lock().expect("the migrations") = migrations;
}

/// Has making the tables fail because the relation already exists.
///
/// # Panics
///
/// As `tables_cannot_be_made` does: where no dump file was made, the folder or the migration cannot
/// be written, or a lock on the migrations has been poisoned by a panic while it was held.
#[given(expr = "the tables cannot be made")]
fn the_tables_cannot_be_made(world: &mut Restore) {
    tables_cannot_be_made(world, "relation already exists");
}

/// Has making the tables fail because `why`.
///
/// # Panics
///
/// As `tables_cannot_be_made` does: where no dump file was made, `why` holds a quotation mark, the
/// folder or the migration cannot be written, or a lock on the migrations has been poisoned by a
/// panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tables cannot be made because {string}")]
fn the_tables_cannot_be_made_because(world: &mut Restore, why: String) {
    tables_cannot_be_made(world, &why);
}

/// Has `pg_restore` fail saying `words`, or succeed where there are none.
///
/// # Panics
///
/// Where a lock on whether it fails has been poisoned by a panic while it was held.
fn fails_saying(world: &Restore, words: Option<String>) {
    *world.script.fails.lock().expect("whether it fails") = words;
}

/// Has `pg_restore` fail, saying how it ended.
///
/// # Panics
///
/// Where a lock on whether it fails has been poisoned by a panic while it was held.
#[given(expr = "pg_restore fails")]
fn pg_restore_fails(world: &mut Restore) {
    fails_saying(world, Some("pg_restore ended with 1".to_owned()));
}

/// Has `pg_restore` fail saying `words`.
///
/// # Panics
///
/// Where a lock on whether it fails has been poisoned by a panic while it was held.
#[given(expr = "pg_restore fails saying {string}")]
fn pg_restore_fails_saying(world: &mut Restore, words: String) {
    fails_saying(world, Some(words));
}

/// Has `pg_restore` fail saying the address of the scenario's server.
///
/// # Panics
///
/// Where a lock on whether it fails has been poisoned by a panic while it was held.
#[given(expr = "pg_restore fails saying where the server is")]
fn pg_restore_fails_saying_where_the_server_is(world: &mut Restore) {
    let words = format!("could not connect to {}", world.database().url());
    fails_saying(world, Some(words));
}

/// Has `pg_restore` succeed.
///
/// # Panics
///
/// Where a lock on whether it fails has been poisoned by a panic while it was held.
#[given(expr = "pg_restore works")]
fn pg_restore_works(world: &mut Restore) {
    fails_saying(world, None);
}
