//! The steps of `cli/restore.feature`: the restore script, run as its own function over the
//! scenario's own Postgres. The databases it makes are named by the scenario, after the scenario's
//! own database, and dropped by it. The tables are made by the website's own migrations, unless the
//! scenario has them fail. `pg_restore` is the scenario's, so that what it was asked is read and it
//! can be made to fail. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (AI.md section 1).
use crate::database;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_infrastructure::cli::restore::{
    RestoreAsked, RestoreSettings, RestoreWorld, make_tables_by_migrating, run_restore,
};
use croquetscores_infrastructure::database::migrate::migrations_directory;
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};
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

/// Gives the script the name of a database of the scenario's own that is not there.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world.
#[given(expr = "the name of a database that is not there")]
fn the_name_of_a_database_that_is_not_there(world: &mut Restore) {
    world.name = Some(world.a_name_of_its_own());
}

/// Gives the script the name of a database of the scenario's own that is not there, filled out to
/// `letters` letters.
///
/// # Panics
///
/// Where the scenario's own name is longer than `letters` already.
#[given(expr = "the name of a database that is not there, of {int} letters")]
fn the_name_of_a_database_of_so_many_letters(world: &mut Restore, letters: usize) {
    let name = format!("{:x<letters$}", world.a_name_of_its_own());
    assert_eq!(name.len(), letters, "The name is longer already.");
    world.made.push(name.clone());
    world.name = Some(name);
}

/// Gives the script the name of a database of the scenario's own that is not there, with a hyphen
/// in it.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world.
#[given(expr = "the name of a database that is not there, with a hyphen in it")]
fn the_name_of_a_database_with_a_hyphen(world: &mut Restore) {
    let name = format!("{}-too", world.a_name_of_its_own());
    world.made.push(name.clone());
    world.name = Some(name);
}

/// Makes a database of the scenario's own, and gives the script its name.
///
/// # Panics
///
/// Where the server cannot be reached, or does not make the database.
#[given(expr = "the name of a database that is there")]
async fn the_name_of_a_database_that_is_there(world: &mut Restore) {
    let name = world.a_name_of_its_own();
    // The name is vouched for to sqlx: it is the harness's own, with a word after it.
    sqlx::raw_sql(AssertSqlSafe(format!("create database \"{name}\"")))
        .execute(&world.database().pool())
        .await
        .expect("the database made");
    world.name = Some(name);
}

#[given(expr = "no database name is given")]
fn no_database_name_is_given(world: &mut Restore) {
    world.name = None;
}

/// What is between the quotation marks is taken as it is written, backslashes included. Never
/// added to the databases to drop: a name a scenario writes out is one the script refuses.
#[given(regex = r#"^the database name "(.*)"$"#)]
fn the_database_name(world: &mut Restore, name: String) {
    world.name = Some(name);
}

/// Writes a dump file in a folder of the scenario's own.
///
/// # Panics
///
/// Where the folder or the file cannot be written in the system's temporary folder.
#[given(expr = "a dump file")]
fn a_dump_file(world: &mut Restore) {
    let folder = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_restore_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&folder).expect("a folder for the file");
    let file = folder.join("2026-10-13-10-00-00.dump");
    std::fs::write(&file, "a dump").expect("the file written");
    world.folder = Some(folder);
    world.file = Some(file);
}

#[given(expr = "no dump file is given")]
fn no_dump_file_is_given(world: &mut Restore) {
    world.file_is_given = false;
}

/// Removes the dump file that was made.
///
/// # Panics
///
/// Where no dump file was made, or it cannot be removed.
#[given(expr = "the dump file is not there")]
fn the_dump_file_is_not_there(world: &mut Restore) {
    let file = world.file.as_ref().expect("No dump file was made.");
    std::fs::remove_file(file).expect("the file removed");
}

#[given(regex = r#"^the settings name pg_dump as "(.*)"$"#)]
fn the_settings_name_pg_dump_as(world: &mut Restore, program: String) {
    world.pg_dump = Some(program);
}

#[given(expr = "no server is named")]
fn no_server_is_named(world: &mut Restore) {
    world.server = Server::Unnamed;
}

#[given(expr = "the server is named {string}")]
fn the_server_is_named(world: &mut Restore, address: String) {
    world.server = Server::Named(address);
}

/// Port 1 of this computer, which nothing listens on, so that the connection is refused at once.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world, and its address is one `Url`
/// reads and can be given another host and port.
#[given(expr = "the server is one that is not there")]
fn the_server_is_not_there(world: &mut Restore) {
    let mut url = Url::parse(&world.database().url()).expect("the scenario's address");
    url.set_host(Some("127.0.0.1")).expect("a host");
    url.set_port(Some(1)).expect("a port");
    world.server = Server::Named(url.into());
}

/// The scenario's own server, by the name of a database nobody made: the script asks the server
/// from the server's own database, whatever the address names.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world, and its address is one `Url`
/// reads.
#[given(expr = "the server is named by a database that is not there")]
fn the_server_is_named_by_a_database_that_is_not_there(world: &mut Restore) {
    let nowhere = format!("{}_never_made", world.database().name());
    world.server = Server::Named(world.address_of(&nowhere));
}

// What the migrations do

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

// What pg_restore does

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

// Running it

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

// What was made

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

// How it went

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

// What it says as it goes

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
