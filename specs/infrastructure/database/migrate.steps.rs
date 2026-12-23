//! The steps of `migrate.feature`, carried out against the runner of the site's migrations, on a
//! database of the scenario's own. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (AI.md section 1).
use crate::database;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use croquetscores_infrastructure::database::migrate::{
    MigrateError, migrate, migrations_directory,
};
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use sqlx::AssertSqlSafe;

/// The table every database migrated so far has. Written out here and not taken from the runner,
/// so that a runner that came to make another table would be found out by the scenarios that
/// stand on this one.
const AS_SCHEMA_MIGRATIONS_RECORDS: &str = "
    create table if not exists schema_migrations (
        name       text        primary key,
        applied_at timestamptz not null default now()
    )";

static FOLDERS: AtomicU32 = AtomicU32::new(0);

#[derive(Default, World)]
struct Migrating {
    database: Option<ScenarioDatabase>,
    /// The folder of migrations a scenario wrote for itself, where it did. Otherwise the site's
    /// own.
    folder: Option<PathBuf>,
    /// How each run of the migrations ended, in the order they were begun.
    runs: Vec<Result<Vec<String>, MigrateError>>,
}

impl std::fmt::Debug for Migrating {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Migrating").finish_non_exhaustive()
    }
}

impl Migrating {
    /// The scenario's database.
    ///
    /// # Panics
    ///
    /// Where no database has been made yet.
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("No database was made.")
    }

    /// The folder the migrations are read from: the scenario's own where it wrote one, and
    /// otherwise the site's.
    fn directory(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(migrations_directory)
    }

    /// The folder of migrations the scenario wrote for itself.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made one.
    fn folder(&self) -> &Path {
        self.folder
            .as_deref()
            .expect("No folder of migrations was made.")
    }

    /// How the one run of the migrations ended.
    ///
    /// # Panics
    ///
    /// Where the migrations were not run exactly once.
    fn run(&self) -> &Result<Vec<String>, MigrateError> {
        assert_eq!(self.runs.len(), 1, "The migrations were not applied once.");
        &self.runs[0]
    }

    /// The migrations the one run applied.
    ///
    /// # Panics
    ///
    /// Where the migrations were not run exactly once, as `run` does, or the run was refused.
    fn applied(&self) -> &[String] {
        self.run()
            .as_ref()
            .unwrap_or_else(|failure| panic!("Migrating was refused: {failure}"))
    }

    /// What the one run of the migrations was refused with.
    ///
    /// # Panics
    ///
    /// Where the migrations were not run exactly once, as `run` does, or the run was not refused.
    fn refusal(&self) -> &MigrateError {
        self.run().as_ref().expect_err("Migrating was not refused.")
    }

    /// Runs the scenario's own `sql` in its database.
    ///
    /// # Panics
    ///
    /// Where no database has been made yet, or the database does not take the statement.
    async fn execute(&self, sql: String) {
        sqlx::raw_sql(AssertSqlSafe(sql))
            .execute(&self.database().pool())
            .await
            .expect("the scenario's own statement");
    }

    /// Whether the database has a table called `table`.
    ///
    /// # Panics
    ///
    /// Where no database has been made yet, or the database cannot be asked.
    async fn exists(&self, table: &str) -> bool {
        sqlx::query_scalar("select to_regclass($1) is not null")
            .bind(table)
            .fetch_one(&self.database().pool())
            .await
            .expect("whether the table exists")
    }

    /// Whether the migration `name` is recorded as applied.
    ///
    /// # Panics
    ///
    /// Where no database has been made yet, or it cannot be asked, as where it has no table of the
    /// migrations applied.
    async fn is_recorded(&self, name: &str) -> bool {
        sqlx::query_scalar("select exists (select from schema_migrations where name = $1)")
            .bind(name)
            .fetch_one(&self.database().pool())
            .await
            .expect("whether the migration is recorded")
    }

    /// Writes a migration called `name` into the scenario's folder.
    ///
    /// # Panics
    ///
    /// Where the scenario has made no folder of migrations, or the file cannot be written.
    fn write(&self, name: &str, contents: &str) {
        std::fs::write(self.folder().join(name), contents).expect("a file in the folder");
    }
}

/// Makes the scenario's database with no tables in it.
///
/// # Panics
///
/// Where the database server cannot be found or reached, or does not make the database, as
/// `ScenarioDatabase::create_empty` says.
#[given(expr = "a database with no tables")]
async fn a_database_with_no_tables(world: &mut Migrating) {
    world.database = Some(ScenarioDatabase::create_empty().await);
}

/// Makes the scenario's database and runs the site's migrations on it with the runner.
///
/// # Panics
///
/// Where the database server cannot be found or reached or does not make the database, or where the
/// runner is refused the site's migrations.
#[given(expr = "a migrated database")]
async fn a_migrated_database(world: &mut Migrating) {
    world.database = Some(ScenarioDatabase::create_empty().await);
    migrate(&world.database().pool(), &migrations_directory())
        .await
        .expect("the site's migrations");
}

// The harness's own database has the tables and no record of them, since it is made by sending
// the files and not by a runner. The record is added here as `AS_SCHEMA_MIGRATIONS_RECORDS` has it.
/// Makes the scenario's database with the site's tables, and records every migration as applied in
/// `schema_migrations`.
///
/// # Panics
///
/// Where the database server cannot be found or reached or does not make the database, where the
/// site's migrations cannot be read or one is not named in text, or where the database does not
/// take the record.
#[given(expr = "a database migrated already, as schema_migrations records it")]
async fn migrated_already(world: &mut Migrating) {
    world.database = Some(ScenarioDatabase::create().await);
    world.execute(AS_SCHEMA_MIGRATIONS_RECORDS.to_owned()).await;
    for entry in std::fs::read_dir(migrations_directory()).expect("the site's migrations") {
        let name = entry
            .expect("a migration")
            .file_name()
            .into_string()
            .expect("a name that is text");
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the site reads a migration by its lower-case `.sql`, and so do these steps"
        )]
        if name.ends_with(".sql") {
            sqlx::query("insert into schema_migrations (name) values ($1)")
                .bind(&name)
                .execute(&world.database().pool())
                .await
                .expect("the record of a migration");
        }
    }
}

/// Makes a folder of migrations of the scenario's own.
///
/// # Panics
///
/// Where the folder cannot be made.
#[given(expr = "a folder of migrations")]
fn a_folder_of_migrations(world: &mut Migrating) {
    let folder = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_migrations_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&folder).expect("a folder of migrations");
    world.folder = Some(folder);
}

#[given(expr = "a folder of migrations that is not there")]
fn a_folder_that_is_not_there(world: &mut Migrating) {
    world.folder = Some(std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_migrations_{}_{}_not_there",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    )));
}

/// Writes the migration `name`, making the table `table`, into the scenario's folder.
///
/// # Panics
///
/// Where the scenario has made no folder of migrations, or the file cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the migration {string} making the table {string}")]
fn a_migration_making(world: &mut Migrating, name: String, table: String) {
    world.write(&name, &format!("create table \"{table}\" (id integer);"));
}

/// Writes the migration `name` into the scenario's folder, making the table `table` and then
/// failing.
///
/// # Panics
///
/// Where the scenario has made no folder of migrations, or the file cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the migration {string} making the table {string} and then failing")]
fn a_migration_failing(world: &mut Migrating, name: String, table: String) {
    world.write(
        &name,
        &format!("create table \"{table}\" (id integer);\nselect 1 / 0;"),
    );
}

/// Writes the migration `name` into the scenario's folder, and applies and records it in
/// `schema_migrations`.
///
/// # Panics
///
/// Where the scenario has made no folder of migrations or the file cannot be written, where no
/// database has been made yet, or where the database does not take the table or its record.
#[given(expr = "the migration {string} applied already, as schema_migrations records it")]
async fn applied_already(world: &mut Migrating, name: String) {
    world.write(&name, "create table applied_before (id integer);");
    world.execute(AS_SCHEMA_MIGRATIONS_RECORDS.to_owned()).await;
    world
        .execute("create table applied_before (id integer)".to_owned())
        .await;
    sqlx::query("insert into schema_migrations (name) values ($1)")
        .bind(&name)
        .execute(&world.database().pool())
        .await
        .expect("the record of a migration");
}

/// Writes the file `name`, which is not SQL, into the scenario's folder.
///
/// # Panics
///
/// Where the scenario has made no folder of migrations, or the file cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the file {string} beside the migrations")]
fn a_file_beside(world: &mut Migrating, name: String) {
    world.write(&name, "This is not SQL, and would fail if it were sent.");
}

/// Runs the migrations once, keeping how the run ended.
///
/// # Panics
///
/// Where no database has been made yet.
#[when(expr = "the migrations are applied")]
async fn the_migrations_are_applied(world: &mut Migrating) {
    let outcome = migrate(&world.database().pool(), &world.directory()).await;
    world.runs.push(outcome);
}

/// Runs the migrations twice at once, keeping how each run ended.
///
/// # Panics
///
/// Where no database has been made yet.
#[when(expr = "the migrations are applied by two runs at once")]
async fn applied_by_two_runs(world: &mut Migrating) {
    let pool = world.database().pool();
    let directory = world.directory();
    let (one, other) = tokio::join!(migrate(&pool, &directory), migrate(&pool, &directory));
    world.runs.push(one);
    world.runs.push(other);
}

/// Checks the database has the table `table`.
///
/// # Panics
///
/// Where no database has been made yet or it cannot be asked, or where it has no such table.
#[then(expr = "the table {string} exists")]
async fn the_table_exists(world: &mut Migrating, table: String) {
    assert!(world.exists(&table).await, "There is no table {table}.");
}

/// Checks the database has no table `table`.
///
/// # Panics
///
/// Where no database has been made yet or it cannot be asked, or where it has such a table.
#[then(expr = "the table {string} does not exist")]
async fn the_table_does_not_exist(world: &mut Migrating, table: String) {
    assert!(!world.exists(&table).await, "There is a table {table}.");
}

/// Checks the migration `name` is recorded as applied.
///
/// # Panics
///
/// Where no database has been made yet or it cannot be asked, or where the migration is not
/// recorded.
#[then(expr = "{string} is recorded as applied")]
async fn is_recorded_as_applied(world: &mut Migrating, name: String) {
    assert!(world.is_recorded(&name).await, "{name} is not recorded.");
}

/// Checks the migration `name` is not recorded as applied.
///
/// # Panics
///
/// Where no database has been made yet or it cannot be asked, or where the migration is recorded.
#[then(expr = "{string} is not recorded as applied")]
async fn is_not_recorded_as_applied(world: &mut Migrating, name: String) {
    assert!(!world.is_recorded(&name).await, "{name} is recorded.");
}

/// Checks the one run applied no migration.
///
/// # Panics
///
/// Where the migrations were not run exactly once, the run was refused, or it applied any.
#[then(expr = "no migration is applied")]
fn no_migration_is_applied(world: &mut Migrating) {
    assert_eq!(world.applied(), &[] as &[String]);
}

/// Checks the one run applied the migration `name` and no other.
///
/// # Panics
///
/// Where the migrations were not run exactly once, the run was refused, or it applied anything
/// else.
#[then(expr = "the only migration applied is {string}")]
fn the_only_migration_applied_is(world: &mut Migrating, name: String) {
    assert_eq!(world.applied(), &[name]);
}

/// Checks the first migration the one run applied is `name`.
///
/// # Panics
///
/// Where the migrations were not run exactly once, the run was refused, or it applied another
/// first, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first migration applied is {string}")]
fn the_first_applied_is(world: &mut Migrating, name: String) {
    assert_eq!(world.applied().first(), Some(&name));
}

/// Checks the second migration the one run applied is `name`.
///
/// # Panics
///
/// Where the migrations were not run exactly once, the run was refused, or it applied another
/// second, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second migration applied is {string}")]
fn the_second_applied_is(world: &mut Migrating, name: String) {
    assert_eq!(world.applied().get(1), Some(&name));
}

/// Checks the one run was refused with `code`.
///
/// # Panics
///
/// Where the migrations were not run exactly once, or the run was not refused, or was refused with
/// another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "migrating is refused with {string}")]
fn is_refused_with(world: &mut Migrating, code: String) {
    assert_eq!(world.refusal().code(), code);
}

/// Checks the one run was refused for the migration `expected` failing.
///
/// # Panics
///
/// Where the migrations were not run exactly once, or the run was not refused, was refused for
/// something other than a migration failing, or for another migration.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the migration that failed is {string}")]
fn the_migration_that_failed_is(world: &mut Migrating, expected: String) {
    match world.refusal() {
        MigrateError::MigrationFailed { name, .. } => assert_eq!(name, &expected),
        other => panic!("Migrating was refused with {}.", other.code()),
    }
}

/// Checks the migrations were run twice, and neither run was refused.
///
/// # Panics
///
/// Where they were not run twice, or a run was refused.
#[then(expr = "neither run is refused")]
fn neither_run_is_refused(world: &mut Migrating) {
    assert_eq!(world.runs.len(), 2);
    for run in &world.runs {
        if let Err(failure) = run {
            panic!("A run was refused: {failure}");
        }
    }
}

/// Checks every one of the site's migrations was applied by one run, and none by both.
///
/// # Panics
///
/// Where the site's migrations cannot be read or one is not named in text, or where what the runs
/// applied is not each of them once.
#[then(expr = "each migration was applied by one run")]
fn each_was_applied_by_one_run(world: &mut Migrating) {
    let mut applied: Vec<&String> = world.runs.iter().flatten().flatten().collect();
    applied.sort();
    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "the site reads a migration by its lower-case `.sql`, and so do these steps"
    )]
    let mut files: Vec<String> = std::fs::read_dir(migrations_directory())
        .expect("the site's migrations")
        .map(|entry| {
            entry
                .expect("a migration")
                .file_name()
                .into_string()
                .expect("a name that is text")
        })
        .filter(|name| name.ends_with(".sql"))
        .collect();
    files.sort();
    assert_eq!(applied, files.iter().collect::<Vec<_>>());
}

/// What the runner carries out of these steps: `migrate.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/database/migrate.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database and a folder are removed once their scenario is over,
                // whether it passed or not.
                let writer = Migrating::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            let Some(world) = world else { return };
                            if let Some(folder) = world.folder.take() {
                                let _ = std::fs::remove_dir_all(folder);
                            }
                            if let Some(database) = world.database.take() {
                                database.discard().await;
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
