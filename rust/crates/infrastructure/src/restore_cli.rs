//! The script that makes a database, makes the website's tables in it, and puts a backup file's
//! data into them (`restore_cli.feature`).
//!
//! It reads what either site's backup wrote, since both are `pg_dump`'s own, and is told what the
//! TypeScript site's script is told: a name and a file.

use std::path::Path;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use url::Url;

use crate::maintenance::Exit;
use crate::migrate::migrate;
use crate::pg_restore::pg_restore_program_for;
use crate::pool::{PoolSettings, connected_to, create_pool};
use crate::without_address::without_address;

/// What the script is told, as its settings give it. Written out for debugging without the
/// database's address, since the address holds the database's password.
#[derive(Clone, PartialEq, Eq)]
pub struct RestoreSettings {
    /// `DATABASE_URL`: where the Postgres is, and who it is asked as. Its own database is not the
    /// one made, and is not touched.
    pub database_url: Option<String>,
    /// `PG_DUMP_PATH`, which names where `pg_restore` is as well: it is beside `pg_dump`
    /// (`pg_restore.feature`).
    pub pg_dump_path: Option<String>,
}

impl std::fmt::Debug for RestoreSettings {
    // The address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RestoreSettings")
            .field("pg_dump_path", &self.pg_dump_path)
            .finish_non_exhaustive()
    }
}

/// What `pg_restore` is asked for. Written out for debugging without the address either, for the
/// same reason.
#[derive(Clone, PartialEq, Eq)]
pub struct RestoreAsked {
    /// The address of the database the file's data is put into, whose tables have been made.
    pub address: String,
    /// The dump read.
    pub file: String,
    /// The `pg_restore` run, where it is not the one on the path.
    pub program: Option<String>,
}

impl std::fmt::Debug for RestoreAsked {
    // The address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RestoreAsked")
            .field("file", &self.file)
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait RestoreWorld: Send + Sync {
    /// Makes the website's tables in the empty database at the address, as
    /// `make_tables_by_migrating` does.
    ///
    /// # Errors
    ///
    /// What went wrong, with Postgres's own reason as its source where it has one.
    async fn make_tables(&self, address: &str) -> Result<(), Failure>;

    /// Puts the data of the file into the tables of the database at the address
    /// (`pg_restore.feature`).
    ///
    /// # Errors
    ///
    /// With what went wrong as what it says, where it could not.
    async fn restore(&self, asked: &RestoreAsked) -> Result<(), Failure>;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

/// Makes the website's tables in the database at `address` as every database of the website's is
/// made them: by the migrations in `directory`.
///
/// # Errors
///
/// Where the address is not one, or a migration could not be read or failed. A migration that
/// failed says which it was, and has Postgres's reason as its source.
pub async fn make_tables_by_migrating(address: &str, directory: &Path) -> Result<(), Failure> {
    let pool = create_pool(address, PoolSettings::default())?;
    let migrated = migrate(&pool, directory).await;
    pool.close().await;
    migrated?;
    Ok(())
}

// What went wrong, with what caused it where that is said apart: a migration that fails says only
// which it was, and Postgres's reason is its source, without which nobody could put it right. A
// source whose words end what is already said is not said again, as the database driver's own
// failures end with their source's words. Only at the end, and not anywhere in it, so that a
// short reason that happens to be among the words before it is still said.
fn why_of(failure: &(dyn std::error::Error + 'static)) -> String {
    let mut why = failure.to_string();
    let mut source = failure.source();
    while let Some(cause) = source {
        let words = cause.to_string();
        if !why.ends_with(&words) {
            why.push(' ');
            why.push_str(&words);
        }
        source = cause.source();
    }
    why
}

// What a database made here may be called. It is put in a statement as an identifier, quoted, so
// what is allowed is what needs no more than that; and a name with a hyphen, as the development
// database has, is one.
fn is_a_name(name: &str) -> bool {
    (1..=63).contains(&name.len())
        && name
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || each == b'_' || each == b'-')
}

// The last of a path, as either kind of computer writes one.
fn name_of_file(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

// `address` with another database for its own. The database is one of two: the server's own, or a
// name `is_a_name` has passed, so it is written into the address as it is.
fn with_database(address: &str, database: &str) -> Result<String, url::ParseError> {
    let mut url = Url::parse(address)?;
    url.set_path(&format!("/{database}"));
    Ok(url.into())
}

struct Run<'a> {
    name: &'a str,
    file: &'a str,
    database_url: &'a str,
    settings: &'a RestoreSettings,
    world: &'a dyn RestoreWorld,
}

impl Run<'_> {
    fn safe(&self, failure: &Failure) -> String {
        without_address(&why_of(&**failure), Some(self.database_url))
    }

    // A connection to the server's own database, which is there whatever else is, since the one
    // being made cannot be asked of from itself. One connection and not a pool: a pool tries a
    // server that refuses it again and again until its time is up, and then says only that it
    // waited, where the administrator wants to be told at once that the server is not there. It
    // is connected to as a pool would be (pool.feature).
    async fn server(&self) -> Result<PgConnection, Failure> {
        let address = with_database(self.database_url, "postgres")?;
        Ok(PgConnection::connect(&connected_to(&address)).await?)
    }

    // Makes the database, where there is none of the name. `created` is set once it is made, so
    // that whoever is told of a failure knows whether there is one of this run's to drop.
    async fn create(&self, created: &mut bool) -> Result<Exit, Failure> {
        let (name, world) = (self.name, self.world);
        let mut server = self.server().await?;
        let there = sqlx::query("select 1 from pg_database where datname = $1")
            .bind(name)
            .fetch_optional(&mut server)
            .await?;
        if there.is_some() {
            world.say(&format!(
                "A database called {name} is already there. It is not restored into: a restore only makes a database."
            ));
            return Ok(Exit::Failure);
        }
        // The name is vouched for to sqlx: it is letters, digits, hyphens and underscores, and is
        // quoted.
        sqlx::raw_sql(AssertSqlSafe(format!("create database \"{name}\"")))
            .execute(&mut server)
            .await?;
        *created = true;
        world.say(&format!("Database '{name}' was created"));
        // Not kept open while the file is imported, which may be long enough for whatever is
        // between here and the server to close a connection nothing is said on.
        server.close().await?;
        Ok(Exit::Success)
    }

    // Has the website's tables made in the database that was made, and the file's data put into
    // them.
    async fn import(&self) -> Result<(), Failure> {
        let (name, world) = (self.name, self.world);
        let address = with_database(self.database_url, name)?;
        // The tables are the migrations' and not the file's: the first migration refuses a
        // database that already has the world ranking players' tables, so one given them by the
        // file could never be migrated. Restoring only the events and the keys from the file
        // first was tried on the TypeScript site and rejected: pg_restore, asked for a table by
        // name, leaves out its keys and indexes.
        world.make_tables(&address).await?;
        world.say("The website's tables were made");
        // Said before it begins, since the import is the part that takes a while, and a script
        // that is silent that long cannot be told from one that has stopped. By the file's own
        // name, and not the whole of where it is.
        world.say(&format!("Importing '{}'...", name_of_file(self.file)));
        world
            .restore(&RestoreAsked {
                address,
                file: self.file.to_owned(),
                program: pg_restore_program_for(self.settings.pg_dump_path.as_deref()),
            })
            .await?;
        world.say(&format!(
            "The database {name} was made, and the file was restored into it."
        ));
        world.say(&format!(
            "The read models are still to be made: with DATABASE_URL naming {name}, run npm run db:rebuild-read-models."
        ));
        Ok(())
    }

    // Only the one it made, which it knows it did since it found none of the name before it
    // began.
    async fn drop_what_was_made(&self) -> Result<(), Failure> {
        let mut server = self.server().await?;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "drop database if exists \"{}\" with (force)",
            self.name
        )))
        .execute(&mut server)
        .await?;
        Ok(server.close().await?)
    }

    async fn run(&self) -> Exit {
        let (name, world) = (self.name, self.world);
        let mut created = false;
        let outcome = match self.create(&mut created).await {
            Ok(Exit::Success) => self.import().await.map(|()| Exit::Success),
            other => other,
        };
        let failure = match outcome {
            Ok(exit) => return exit,
            Err(failure) => failure,
        };
        world.say("The restore failed.");
        world.say(&format!("Why: {}", self.safe(&failure)));
        if created {
            match self.drop_what_was_made().await {
                Ok(()) => world.say(&format!("The database {name} it made was dropped.")),
                Err(dropping) => world.say(&format!(
                    "The database {name} it made could not be dropped: {}",
                    self.safe(&dropping)
                )),
            }
        }
        Exit::Failure
    }
}

/// The script's work, with the arguments as the command line gives them: makes a database of the
/// name, makes the website's tables in it, and puts the file's data into them. Never into a
/// database that was there, and where it fails the one it made is dropped.
pub async fn run_restore(
    args: &[String],
    settings: &RestoreSettings,
    world: &dyn RestoreWorld,
) -> Exit {
    let [name, file] = args else {
        world.say("Usage: db:restore -- <database name> <dump file>");
        return Exit::Failure;
    };
    if !is_a_name(name) {
        world.say(
            "The name is not one it will make: letters, digits, hyphens and underscores, and no more than 63 of them.",
        );
        return Exit::Failure;
    }
    if !Path::new(file).is_file() {
        world.say(&format!("The file is not there: {file}"));
        return Exit::Failure;
    }
    let Some(database_url) = settings
        .database_url
        .as_deref()
        .filter(|address| !address.is_empty())
    else {
        world.say("The database server is not named: DATABASE_URL.");
        return Exit::Failure;
    };
    Run {
        name,
        file,
        database_url,
        settings,
        world,
    }
    .run()
    .await
}
