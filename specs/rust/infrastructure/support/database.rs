//! A database of its own for every scenario that needs Postgres. Two scenarios sharing one set of
//! tables would pass or fail by the order they ran in, and two runs sharing one, a second terminal
//! or the editor running a scenario while the suite runs, would do the same.
//!
//! Every database made here is named for the prefix and the process that made it, so that one left
//! behind by a run that was killed is dropped by the next, and a run still going is not touched.
//! The prefix is not the TypeScript harness's, so neither drops the other's.
//!
//! The migrations are the TypeScript site's own, read from where it keeps them, since the tables
//! are one set and the Rust port has no second copy to drift from it.
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool, Row};
use tokio::sync::OnceCell;

// The SQL made here at run time is vouched for to sqlx: it is built from names this harness made
// itself, the prefix, a process number and a count, and from the repository's own migrations, and
// from nothing a scenario says.
const PREFIX: &str = "zzz_delete_me_rust_";

/// The name of the run's template, made the first time a scenario asks for a database.
static TEMPLATE: OnceCell<String> = OnceCell::const_new();
/// How many databases the run has made, which numbers the next.
static MADE: AtomicU32 = AtomicU32::new(0);

/// Where to look: the environment's `DATABASE_URL`, or the one in the repository's own `.env`,
/// which is where the TypeScript harness reads it from. Never printed, since it holds the password.
/// For what is asked of the server rather than of a scenario's database, such as closing one to
/// connections.
///
/// # Panics
///
/// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read, or has no
/// `DATABASE_URL` in it.
pub fn server_url() -> String {
    if let Ok(url) = std::env::var("DATABASE_URL") {
        return url;
    }
    let env = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.env");
    let written = fs::read_to_string(&env).unwrap_or_else(|_| {
        panic!("No DATABASE_URL is set, and there is no .env to read it from. Start the database with: npm run db:up")
    });
    written
        .lines()
        .find_map(|line| line.strip_prefix("DATABASE_URL="))
        .map(|url| url.trim().trim_matches('"').to_owned())
        .expect("the .env has no DATABASE_URL")
}

/// The same server, at another database.
///
/// # Panics
///
/// Where `server` names no database, having no `/` before its query.
fn url_for(server: &str, database: &str) -> String {
    let (without_query, query) = server
        .split_once('?')
        .map_or((server, None), |(front, back)| (front, Some(back)));
    let (front, _) = without_query
        .rsplit_once('/')
        .expect("a database in the url");
    query.map_or_else(
        || format!("{front}/{database}"),
        |query| format!("{front}/{database}?{query}"),
    )
}

/// A connection to the database at `url`.
///
/// # Panics
///
/// Where the database cannot be reached, which says to start it.
async fn connect(url: &str) -> PgConnection {
    PgConnection::connect(url).await.unwrap_or_else(|failure| {
        panic!(
            "No database could be reached. These scenarios run against the container in compose.yaml, started by: npm run db:up ({failure})"
        )
    })
}

/// Whether the run that made a database is over, which is asked of `/proc`. Where there is no
/// `/proc`, on macOS or Windows, no run is taken to be over, and what was left behind waits for a
/// run on a machine that can tell: dropping a run's databases from under it would be worse than
/// leaving them.
fn is_over(process: &str) -> bool {
    Path::new("/proc/self").exists()
        && process
            .parse::<u32>()
            .is_ok_and(|number| !Path::new(&format!("/proc/{number}")).exists())
}

/// Made once for the run, and copied for each scenario: copying a database is a fraction of the
/// cost of running every migration into an empty one.
///
/// # Panics
///
/// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
/// `server_url` says; where the database cannot be reached, as `connect` says; or where the server
/// does not take what is asked of it, a migration cannot be read, or a migration fails.
async fn template() -> &'static str {
    TEMPLATE
        .get_or_init(|| async {
            let server = server_url();
            let mut maintenance = connect(&server).await;

            let left =
                sqlx::query("select datname from pg_database where starts_with(datname, $1)")
                    .bind(PREFIX)
                    .fetch_all(&mut maintenance)
                    .await
                    .expect("the databases");
            for row in left {
                let name: String = row.get("datname");
                let process = name[PREFIX.len()..].split('_').next().unwrap_or_default();
                if is_over(process) {
                    let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                        "drop database if exists \"{name}\" with (force)"
                    )))
                    .execute(&mut maintenance)
                    .await;
                }
            }

            let name = format!("{PREFIX}{}_template", std::process::id());
            sqlx::raw_sql(AssertSqlSafe(format!("create database \"{name}\"")))
                .execute(&mut maintenance)
                .await
                .expect("the template");

            let mut migrated = connect(&url_for(&server, &name)).await;
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../src/infrastructure/database/migrations");
            let mut files: Vec<_> = fs::read_dir(&directory)
                .expect("the migrations")
                .map(|entry| entry.expect("a migration").path())
                .filter(|path| path.extension().is_some_and(|extension| extension == "sql"))
                .collect();
            files.sort();
            for file in files {
                let sql = fs::read_to_string(&file).expect("a migration");
                sqlx::raw_sql(AssertSqlSafe(sql))
                    .execute(&mut migrated)
                    .await
                    .unwrap_or_else(|failure| panic!("{} failed: {failure}", file.display()));
            }
            // Postgres copies a database only while nobody is connected to it.
            migrated.close().await.expect("the template's connection");
            name
        })
        .await
}

/// Drops the run's template. Called once, when the run is over.
///
/// # Panics
///
/// Where the template was made and its server can no longer be found or reached, as `server_url`
/// and `connect` say.
pub async fn finish() {
    if let Some(name) = TEMPLATE.get() {
        let mut maintenance = connect(&server_url()).await;
        let _ = sqlx::raw_sql(AssertSqlSafe(format!(
            "drop database if exists \"{name}\" with (force)"
        )))
        .execute(&mut maintenance)
        .await;
    }
}

/// A scenario's database, made from the template and dropped when the scenario is over. A copy is
/// the same database, so that whatever is done with it can hand one to what drops it.
#[derive(Debug, Clone)]
pub struct ScenarioDatabase {
    name: String,
    pool: PgPool,
}

impl ScenarioDatabase {
    /// A scenario's database, made from the run's template.
    ///
    /// # Panics
    ///
    /// As `template` and `ScenarioDatabase::made_from` do: where the server cannot be found or
    /// reached, or does not take what is asked of it, or a migration cannot be read or fails.
    pub async fn create() -> Self {
        Self::made_from(Some(template().await)).await
    }

    /// A database with no tables in it, for what is said of the migrations themselves.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::made_from` does: where the server cannot be found or reached, or does
    /// not make the database.
    pub async fn create_empty() -> Self {
        Self::made_from(None).await
    }

    /// A database of the scenario's own, copied from `template` or, where there is none, empty.
    ///
    /// # Panics
    ///
    /// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
    /// `server_url` says; where the database cannot be reached, as `connect` says; or where the
    /// server does not make the database, or its address cannot be read.
    async fn made_from(template: Option<&str>) -> Self {
        let name = format!(
            "{PREFIX}{}_{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let copied =
            template.map_or_else(String::new, |template| format!(" template \"{template}\""));
        let mut maintenance = connect(&server_url()).await;
        sqlx::raw_sql(AssertSqlSafe(format!("create database \"{name}\"{copied}")))
            .execute(&mut maintenance)
            .await
            .expect("the scenario's database");
        // Two, since a request holds one for its transaction and a scenario looks at the result
        // from another.
        // Lazy, so that no connection is opened before a scenario has said how the database is set:
        // a connection takes the database's settings as they are when it is opened.
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect_lazy(&url_for(&server_url(), &name))
            .expect("the scenario's pool");
        Self { name, pool }
    }

    /// Where the database is, for a connection made by something other than the scenario.
    ///
    /// # Panics
    ///
    /// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
    /// `server_url` says; or where its address names no database, as `url_for` says.
    pub fn url(&self) -> String {
        url_for(&server_url(), &self.name)
    }

    /// The database's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The pool a unit of work takes its connection from.
    pub fn pool(&self) -> PgPool {
        self.pool.clone()
    }

    /// A connection of its own to the scenario's database, outside the pool.
    ///
    /// # Panics
    ///
    /// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
    /// `server_url` says; or where the database cannot be reached, as `connect` says.
    pub async fn connect(&self) -> PgConnection {
        connect(&url_for(&server_url(), &self.name)).await
    }

    /// Drops the database, with whatever is still connected to it.
    ///
    /// # Panics
    ///
    /// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
    /// `server_url` says; or where the database cannot be reached, as `connect` says.
    pub async fn discard(self) {
        self.pool.close().await;
        let mut maintenance = connect(&server_url()).await;
        let _ = sqlx::raw_sql(AssertSqlSafe(format!(
            "drop database if exists \"{}\" with (force)",
            self.name
        )))
        .execute(&mut maintenance)
        .await;
    }
}
