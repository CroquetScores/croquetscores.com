//! The steps of `cli/restore.feature`: the restore script, run as its own function over the
//! scenario's own Postgres. The databases it makes are named by the scenario, after the scenario's
//! own database, and dropped by it. The tables are made by the website's own migrations, unless the
//! scenario has them fail. `pg_restore` is the scenario's, so that what it was asked is read and it
//! can be made to fail. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (AI.md section 1).

// The steps, a module for each part.
#[path = "support/restore/how_it_went.rs"]
mod how_it_went;
#[path = "support/restore/migrations_and_pg_restore.rs"]
mod migrations_and_pg_restore;
#[path = "support/restore/names_and_file.rs"]
mod names_and_file;
#[path = "support/restore/running_and_made.rs"]
mod running_and_made;
#[path = "support/restore/what_it_says.rs"]
mod what_it_says;

pub use what_it_says::carried_out;

use crate::database;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_infrastructure::cli::Exit;
use croquetscores_infrastructure::cli::restore::{
    RestoreAsked, RestoreSettings, RestoreWorld, make_tables_by_migrating, run_restore,
};
use croquetscores_infrastructure::database::migrate::migrations_directory;
use cucumber::World;
use database::ScenarioDatabase;
use sqlx::{Connection, PgConnection, Row};
use url::Url;

/// The folders the scenarios of this run have made, counted so that no two have one name.
static FOLDERS: AtomicU32 = AtomicU32::new(0);

/// The four the backup is of, and the migrations' own, which says they ran.
const WEBSITES_TABLES: [&str; 5] = [
    "events",
    "account_keys",
    "ac_world_ranking_players",
    "gc_world_ranking_players",
    "schema_migrations",
];

/// The website's tables that the database at `address` has, asked from a connection of its own.
///
/// # Panics
///
/// Where the database at `address` cannot be reached or asked what tables it has, or the connection
/// to it cannot be closed.
async fn tables_at(address: &str) -> Vec<String> {
    let mut connection = PgConnection::connect(address)
        .await
        .expect("a connection to the database");
    let found = sqlx::query(
        "select table_name::text from information_schema.tables
         where table_schema = 'public' and table_name = any($1)",
    )
    .bind(WEBSITES_TABLES.map(str::to_owned).to_vec())
    .fetch_all(&mut connection)
    .await
    .expect("the tables");
    connection.close().await.expect("the connection closed");
    found.iter().map(|row| row.get("table_name")).collect()
}

/// The world the script is given: the scenario's migrations, `pg_restore` and screen.
struct Script {
    /// Where the migrations that make the tables are read from: the website's own, or a folder of
    /// the scenario's whose one migration fails.
    migrations: Mutex<PathBuf>,
    /// What `pg_restore` says where it fails.
    fails: Mutex<Option<String>>,
    calls: Mutex<Vec<RestoreAsked>>,
    /// What had been said when `pg_restore` was asked to begin.
    said_when_restored: Mutex<Option<Vec<String>>>,
    /// The website's tables the database had when `pg_restore` was asked to begin.
    tables_when_restored: Mutex<Option<Vec<String>>>,
    said: Mutex<Vec<String>>,
}

#[async_trait]
impl RestoreWorld for Script {
    // The script's own way of making them, so that a failure is the migrations' as they fail, and
    // what is said of it is what the script makes of a real failure of theirs.
    /// Makes the website's tables in the empty database at the address.
    ///
    /// # Panics
    ///
    /// Where a lock on the migrations has been poisoned by a panic while it was held.
    async fn make_tables(&self, address: &str) -> Result<(), Failure> {
        let migrations = self.migrations.lock().expect("the migrations").clone();
        make_tables_by_migrating(address, &migrations).await
    }

    /// Puts the data of the file into the tables of the database at the address.
    ///
    /// # Panics
    ///
    /// Where a lock on the calls, on what was said, on the tables or on whether it fails has been
    /// poisoned by a panic while it was held; or as `tables_at` does: where the database at the
    /// address cannot be reached or asked what tables it has.
    async fn restore(&self, asked: &RestoreAsked) -> Result<(), Failure> {
        self.calls.lock().expect("the calls").push(asked.clone());
        *self.said_when_restored.lock().expect("what was said") =
            Some(self.said.lock().expect("what was said").clone());
        let tables = tables_at(&asked.address).await;
        *self.tables_when_restored.lock().expect("the tables") = Some(tables);
        match self.fails.lock().expect("whether it fails").as_ref() {
            Some(words) => Err(words.clone().into()),
            None => Ok(()),
        }
    }

    /// Says `line` to whoever ran the script.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn say(&self, line: &str) {
        self.said
            .lock()
            .expect("what was said")
            .push(line.to_owned());
    }
}

/// What a scenario of the restore script knows: its own database, what the script is given, the
/// world it is given, and how it ended.
#[derive(World)]
#[world(init = Self::new)]
struct Restore {
    /// The scenario's own database, which stands for the one `DATABASE_URL` names: the script is
    /// asked to make another on the same server, and this one is asked what the server has.
    database: Option<ScenarioDatabase>,
    /// The name given, or nothing where none was.
    name: Option<String>,
    /// The names of the databases that may have been made, to drop.
    made: Vec<String>,
    folder: Option<PathBuf>,
    file: Option<PathBuf>,
    file_is_given: bool,
    pg_dump: Option<String>,
    /// What the server is named as.
    server: Server,
    script: Script,
    exit: Option<Exit>,
}

/// What the script is given as the server's address.
#[derive(Debug, Default)]
enum Server {
    /// The scenario's own.
    #[default]
    Own,
    /// No name at all.
    Unnamed,
    /// This address.
    Named(String),
}

impl std::fmt::Debug for Restore {
    // Not the address, which holds a password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Restore").finish_non_exhaustive()
    }
}

impl Restore {
    /// A scenario with an empty database of its own and nothing yet given to the script.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::create_empty` does: where the database server cannot be reached or
    /// does not make the database.
    async fn new() -> Self {
        Self {
            database: Some(ScenarioDatabase::create_empty().await),
            name: None,
            made: Vec::new(),
            folder: None,
            file: None,
            file_is_given: true,
            pg_dump: None,
            server: Server::Own,
            script: Script {
                migrations: Mutex::new(migrations_directory()),
                fails: Mutex::new(None),
                calls: Mutex::new(Vec::new()),
                said_when_restored: Mutex::new(None),
                tables_when_restored: Mutex::new(None),
                said: Mutex::new(Vec::new()),
            },
            exit: None,
        }
    }

    /// The scenario's own database.
    ///
    /// # Panics
    ///
    /// Never in practice: the scenario's database is made with the world.
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("the scenario's database")
    }

    /// Named after the scenario's own database, which is named as the harness names them, so that
    /// one left behind by a run that was stopped is dropped by a later run as the harness's are
    /// (`support/database/database.rs`), and so that no name here is one of a database that was not
    /// made here.
    ///
    /// # Panics
    ///
    /// Never in practice, as `database` says.
    fn a_name_of_its_own(&mut self) -> String {
        let name = format!("{}_restored", self.database().name());
        if !self.made.contains(&name) {
            self.made.push(name.clone());
        }
        name
    }

    /// The name of the database given to the script.
    ///
    /// # Panics
    ///
    /// Where no name was given.
    fn name(&self) -> &str {
        self.name.as_deref().expect("No database name was given.")
    }

    /// The scenario's own server, at another database.
    ///
    /// # Panics
    ///
    /// Never in practice: the scenario's database is made with the world, and its address is one
    /// `Url` reads.
    fn address_of(&self, database: &str) -> String {
        let mut url = Url::parse(&self.database().url()).expect("the scenario's address");
        url.set_path(&format!("/{database}"));
        url.into()
    }

    /// Whether the name given is a database of the server, asked as the scenario's own.
    ///
    /// # Panics
    ///
    /// Where no name was given, or where the server cannot be asked what databases it has.
    async fn is_there(&self) -> bool {
        sqlx::query("select 1 from pg_database where datname = $1")
            .bind(self.name())
            .fetch_optional(&self.database().pool())
            .await
            .expect("the databases")
            .is_some()
    }

    /// The website's tables that the database of the name given has.
    ///
    /// # Panics
    ///
    /// Where no name was given, or as `tables_at` does: where the database of that name cannot be
    /// reached or asked what tables it has.
    async fn tables(&self) -> Vec<String> {
        tables_at(&self.address_of(self.name())).await
    }

    /// What `pg_restore` was asked, where it was asked once.
    ///
    /// # Panics
    ///
    /// Where `pg_restore` was not asked exactly once, or where a lock on the calls has been
    /// poisoned by a panic while it was held.
    fn called(&self) -> RestoreAsked {
        let calls = self.script.calls.lock().expect("the calls");
        assert_eq!(calls.len(), 1, "pg_restore was not asked once.");
        calls[0].clone()
    }

    /// Everything the script said, a line to each thing.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn said(&self) -> String {
        self.script.said.lock().expect("what was said").join("\n")
    }

    /// What the script had said when `pg_restore` was asked to begin.
    ///
    /// # Panics
    ///
    /// Where `pg_restore` was never asked, or where a lock on what was said has been poisoned by a
    /// panic while it was held.
    fn said_when_restored(&self) -> Vec<String> {
        self.script
            .said_when_restored
            .lock()
            .expect("what was said")
            .clone()
            .expect("pg_restore was never asked.")
    }

    /// How the restore ended.
    ///
    /// # Panics
    ///
    /// Where the restore has not been run.
    fn exit(&self) -> Exit {
        self.exit.expect("The restore was never run.")
    }

    /// Holds that the script said `words`, somewhere in what it said.
    ///
    /// # Panics
    ///
    /// Where the script did not say `words`, or where a lock on what was said has been poisoned by
    /// a panic while it was held.
    fn says(&self, words: &str) {
        let said = self.said();
        assert!(said.contains(words), "It said: {said}");
    }

    /// Runs the restore with the name and the file given, and a third thing where `third` says, and
    /// keeps how it ended.
    ///
    /// # Panics
    ///
    /// Where a lock the script keeps has been poisoned by a panic while it was held, or where the
    /// database `pg_restore` is asked of cannot be reached or asked what tables it has, as
    /// `Script::restore` says.
    async fn run(&mut self, third: bool) {
        let mut args = Vec::new();
        if let Some(name) = &self.name {
            args.push(name.clone());
        }
        if let (true, Some(file)) = (self.file_is_given, &self.file) {
            args.push(file.to_string_lossy().into_owned());
        }
        if third {
            args.push("a third thing".to_owned());
        }
        let settings = RestoreSettings {
            database_url: match &self.server {
                Server::Own => Some(self.database().url()),
                Server::Unnamed => None,
                Server::Named(address) => Some(address.clone()),
            },
            pg_dump_path: self.pg_dump.clone(),
        };
        self.exit = Some(run_restore(&args, &settings, &self.script).await);
    }
}

// The names and the file

// What the migrations do

// What pg_restore does

// Running it

// What was made

// How it went

// What it says as it goes
