//! Numbered .sql files, applied in filename order, each in the same transaction as the row
//! recording that it ran (`migrate.feature`). A migration that fails leaves no trace of having been
//! attempted.
//!
//! The files are the TypeScript site's, read from where it keeps them, and never a copy: the tables
//! are one set, and a second set of files would drift from the first. What has been applied is
//! recorded as that site records it, in the table it makes, by the name of the file and under the
//! lock it takes, so that either runner can be run against a database the other has migrated.

use std::fmt;
use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

// The TypeScript site's own constant. Postgres advisory locks share a single namespace, and the two
// runners have to take the same one to wait on each other.
const MIGRATION_LOCK: i64 = 8_246_113;

/// Why the migrations were not all applied. What it says of itself names what failed and not why:
/// the database's or the computer's own words are its source, for whoever reports it to read.
#[derive(Debug)]
pub enum MigrateError {
    /// The folder of migrations, or one of the files in it, could not be read.
    NotRead {
        /// What could not be read.
        path: PathBuf,
        /// Why.
        cause: std::io::Error,
    },
    /// The database failed before any migration was begun, or between two of them.
    Database(sqlx::Error),
    /// A migration failed, and was rolled back with the row that would have recorded it.
    MigrationFailed {
        /// The migration's file name.
        name: String,
        /// What the database said.
        cause: sqlx::Error,
    },
}

impl MigrateError {
    /// What went wrong, as a code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotRead { .. } => "Migrate.NotRead",
            Self::Database(_) => "Migrate.Database",
            Self::MigrationFailed { .. } => "Migrate.MigrationFailed",
        }
    }
}

impl fmt::Display for MigrateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead { path, .. } => {
                write!(formatter, "{} could not be read.", path.display())
            }
            Self::Database(_) => formatter.write_str("The database failed while migrating."),
            Self::MigrationFailed { name, .. } => write!(formatter, "Migration {name} failed."),
        }
    }
}

impl std::error::Error for MigrateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotRead { cause, .. } => Some(cause),
            Self::Database(cause) | Self::MigrationFailed { cause, .. } => Some(cause),
        }
    }
}

impl From<sqlx::Error> for MigrateError {
    fn from(cause: sqlx::Error) -> Self {
        Self::Database(cause)
    }
}

/// Where the site's migrations are: in the TypeScript site's source, beside the runner they were
/// written for. Read from the checkout this was built in, as that runner reads them from source
/// and not from a build. A program run away from that checkout is told where they are instead,
/// which is why the runner is handed the folder and does not look for it.
#[must_use]
pub fn migrations_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/infrastructure/database/migrations")
}

/// Applies the migrations in `directory` that the database `pool` is for has not had applied, and
/// answers with their names, in the order they were applied.
///
/// # Errors
///
/// `Migrate.NotRead` where the folder or a file in it could not be read, `Migrate.MigrationFailed`
/// where a migration failed, which names it, and `Migrate.Database` where the database failed
/// besides. The migrations applied before a failure stay applied.
pub async fn migrate(pool: &PgPool, directory: &Path) -> Result<Vec<String>, MigrateError> {
    // Reading what has been applied and applying the rest is two steps, and another migrator can
    // arrive between them. It matters for a deployment that starts more than one instance; it never
    // bites the developer who finds it. The lock is held for the whole run.
    //
    // On a connection taken out of the pool for good, and closed when the run is over however it
    // ends, a run that is dropped part way included. The lock belongs to the session, so closing
    // the connection is what lets it go, and a connection given back to the pool with the lock
    // still held would keep every later run waiting.
    let mut connection = pool.acquire().await?.detach();
    let outcome = locked(&mut connection, directory).await;
    // A failure to close says nothing about which migration broke, and the session ends either way.
    let _ = connection.close().await;
    outcome
}

async fn locked(
    connection: &mut PgConnection,
    directory: &Path,
) -> Result<Vec<String>, MigrateError> {
    sqlx::query("select pg_advisory_lock($1)")
        .bind(MIGRATION_LOCK)
        .execute(&mut *connection)
        .await?;

    // As the TypeScript site makes it, word for word, so that whichever runner comes first the
    // other finds the table it expects.
    sqlx::raw_sql(
        "create table if not exists schema_migrations (
            name       text        primary key,
            applied_at timestamptz not null default now()
        )",
    )
    .execute(&mut *connection)
    .await?;

    let already_applied: Vec<String> = sqlx::query_scalar("select name from schema_migrations")
        .fetch_all(&mut *connection)
        .await?;

    let mut applied = Vec::new();
    for name in files_of(directory)? {
        if already_applied.contains(&name) {
            continue;
        }
        let path = directory.join(&name);
        let sql = std::fs::read_to_string(&path).map_err(|cause| MigrateError::NotRead {
            path: path.clone(),
            cause,
        })?;
        apply(connection, &name, sql)
            .await
            .map_err(|cause| MigrateError::MigrationFailed {
                name: name.clone(),
                cause,
            })?;
        applied.push(name);
    }
    Ok(applied)
}

// The names of the .sql files in `directory`, in the order they are applied in.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the TypeScript runner takes `.sql` as it is written, and so does this"
)]
fn files_of(directory: &Path) -> Result<Vec<String>, MigrateError> {
    let not_read = |cause| MigrateError::NotRead {
        path: directory.to_owned(),
        cause,
    };
    let mut names = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(not_read)? {
        // A name that is not text is no migration's: each is recorded by its name, as text.
        if let Ok(name) = entry.map_err(not_read)?.file_name().into_string()
            && name.ends_with(".sql")
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

// One migration and the row recording it, in one transaction. A transaction that is dropped before
// it is committed is rolled back, so a failure of either statement leaves neither behind.
async fn apply(connection: &mut PgConnection, name: &str, sql: String) -> Result<(), sqlx::Error> {
    let mut transaction = connection.begin().await?;
    // The file is sent as it is, since it is many statements and carries no values. It is vouched
    // for to the driver as the repository's own, which is all a migration can be.
    sqlx::raw_sql(AssertSqlSafe(sql))
        .execute(&mut *transaction)
        .await?;
    sqlx::query("insert into schema_migrations (name) values ($1)")
        .bind(name)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await
}
