//! Asking `pg_dump`, the program Postgres comes with, for a copy of some tables of a database
//! (`pg_dump.feature`).
//!
//! What is asked of it is what the TypeScript site asks, argument for argument, so that a file
//! either site has made is the same kind of file, and either can restore what the other backed up.

use std::collections::BTreeMap;
use std::fmt;
use std::process::Stdio;
use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;
use percent_encoding::percent_decode_str;
use url::Url;

/// A program to run, with what it is given.
#[derive(Clone, PartialEq, Eq)]
pub struct Program {
    /// The program, by its name or its path.
    pub command: String,
    /// What it is given on its command line.
    pub args: Vec<String>,
    /// Added to the environment the program is run in.
    pub env: BTreeMap<String, String>,
}

impl std::fmt::Debug for Program {
    // Not its environment, which is where a password is.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Program")
            .field("command", &self.command)
            .field("args", &self.args)
            .finish_non_exhaustive()
    }
}

/// How a program ended, and what it said as it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    /// Its exit code, or nothing where it was ended by a signal.
    pub code: Option<i32>,
    /// What it wrote as its complaint, where it says why it failed.
    pub said: String,
}

/// What runs a program.
#[async_trait]
pub trait RunProgram: Send + Sync {
    /// Runs `program`.
    ///
    /// # Errors
    ///
    /// Where it could not be run at all, as where there is none by that name. A program that ran
    /// and failed is an [`Ended`].
    async fn run(&self, program: &Program) -> std::io::Result<Ended>;
}

/// Runs a program of the computer, as it is found there, and keeps what it says of what went
/// wrong.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProgramOfTheComputer;

#[async_trait]
impl RunProgram for ProgramOfTheComputer {
    async fn run(&self, program: &Program) -> std::io::Result<Ended> {
        let program = program.clone();
        // Waited for on a thread of its own, since a dump takes minutes and nothing else is to be
        // held up for it.
        tokio::task::spawn_blocking(move || {
            let mut command = std::process::Command::new(&program.command);
            command
                .args(&program.args)
                .envs(&program.env)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            // No window of its own, where the computer would open one for a program started by a
            // task that has none: nobody is at the screen a scheduled backup would open it on.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                command.creation_flags(CREATE_NO_WINDOW);
            }
            let output = command.output()?;
            Ok(Ended {
                code: output.status.code(),
                said: String::from_utf8_lossy(&output.stderr).into_owned(),
            })
        })
        .await
        .map_err(std::io::Error::other)?
    }
}

/// What is asked of `pg_dump`.
#[derive(Clone, PartialEq, Eq)]
pub struct PgDumpRequest {
    /// The address of the database.
    pub address: String,
    /// The file it writes.
    pub file: String,
    /// The tables it dumps, and no other.
    pub tables: Vec<String>,
    /// The program to run, as the computer finds it; `pg_dump` where there is none.
    pub program: Option<String>,
}

impl std::fmt::Debug for PgDumpRequest {
    // The address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PgDumpRequest")
            .field("file", &self.file)
            .field("tables", &self.tables)
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

const NOT_AN_ADDRESS: &str = "The website's database is not named by an address Postgres reads.";

/// A database address, as the parts a Postgres program is given it as.
#[derive(Clone, PartialEq, Eq)]
pub struct Connection {
    /// The computer the database is on.
    pub host: String,
    /// The port it listens on.
    pub port: String,
    /// Who signs in.
    pub user: String,
    /// Their password.
    pub password: String,
    /// The database's name.
    pub database: String,
    /// How the connection is encrypted, where the address says.
    pub ssl_mode: Option<String>,
    /// Files the address names for the connection's encryption, by the variable each is given in.
    pub ssl_files: BTreeMap<String, String>,
}

impl std::fmt::Debug for Connection {
    // The password is left out.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Connection")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field("database", &self.database)
            .field("ssl_mode", &self.ssl_mode)
            .field("ssl_files", &self.ssl_files)
            .finish_non_exhaustive()
    }
}

fn decoded(written: &str) -> Option<String> {
    percent_decode_str(written)
        .decode_utf8()
        .ok()
        .map(std::borrow::Cow::into_owned)
}

/// What an address that is not a Postgres address is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAPostgresAddress;

impl fmt::Display for NotAPostgresAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The address is not one Postgres reads.")
    }
}

impl std::error::Error for NotAPostgresAddress {}

impl FromStr for Connection {
    type Err = NotAPostgresAddress;

    /// The parts of `address`. Percent-escapes are undone, so that a name or a password is as it
    /// was written.
    ///
    /// # Errors
    ///
    /// `NotAPostgresAddress` where it is not a Postgres address.
    fn from_str(address: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(address).map_err(|_| NotAPostgresAddress)?;
        if url.scheme() != "postgres" && url.scheme() != "postgresql" {
            return Err(NotAPostgresAddress);
        }
        let asked = |parameter: &str| {
            url.query_pairs()
                .find(|(name, _)| name == parameter)
                .map(|(_, value)| value.into_owned())
                .filter(|value| !value.is_empty())
        };
        let database = decoded(url.path().strip_prefix('/').unwrap_or(url.path()))
            .ok_or(NotAPostgresAddress)?;
        // The brackets an address puts round an IPv6 host are its own, and not part of the host.
        let host = decoded(url.host_str().unwrap_or_default()).ok_or(NotAPostgresAddress)?;
        let host = host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(&host)
            .to_owned();
        // Left empty, pg_dump and pg_restore fall back to the local socket and the user's own name,
        // which is a different database than the address names.
        if host.is_empty() || database.is_empty() {
            return Err(NotAPostgresAddress);
        }
        Ok(Connection {
            host,
            port: url
                .port()
                .map_or_else(|| "5432".to_owned(), |port| port.to_string()),
            user: decoded(url.username()).ok_or(NotAPostgresAddress)?,
            password: decoded(url.password().unwrap_or_default()).ok_or(NotAPostgresAddress)?,
            database,
            ssl_mode: asked("sslmode"),
            // Verifying a certificate needs the file it is verified against, which the address
            // names beside the mode.
            ssl_files: [
                ("sslrootcert", "PGSSLROOTCERT"),
                ("sslcert", "PGSSLCERT"),
                ("sslkey", "PGSSLKEY"),
            ]
            .into_iter()
            .filter_map(|(parameter, variable)| Some((variable.to_owned(), asked(parameter)?)))
            .collect(),
        })
    }
}

/// What a Postgres program is given of `connection` in its environment.
#[must_use]
pub fn environment_of(connection: &Connection) -> BTreeMap<String, String> {
    let mut environment = connection.ssl_files.clone();
    if !connection.password.is_empty() {
        environment.insert("PGPASSWORD".to_owned(), connection.password.clone());
    }
    if let Some(mode) = &connection.ssl_mode {
        environment.insert("PGSSLMODE".to_owned(), mode.clone());
    }
    environment
}

/// The arguments that say which database `connection` is, as a Postgres program takes them.
#[must_use]
pub fn arguments_of(connection: &Connection) -> Vec<String> {
    let mut args = vec![
        "--host".to_owned(),
        connection.host.clone(),
        "--port".to_owned(),
        connection.port.clone(),
    ];
    if !connection.user.is_empty() {
        args.extend(["--username".to_owned(), connection.user.clone()]);
    }
    args.extend(["--dbname".to_owned(), connection.database.clone()]);
    args
}

/// What `request` is asked of `pg_dump` as: the address as its parts, and the password in the
/// environment and not among the arguments, where anybody who can list a computer's programs can
/// read it.
///
/// # Errors
///
/// `PgDump.AddressNotUnderstood` where the address is not one, which is not said.
pub fn pg_dump_program(request: &PgDumpRequest) -> Result<Program, Refused> {
    let connection = Connection::from_str(&request.address)
        .map_err(|_| Refused::new("PgDump.AddressNotUnderstood", NOT_AN_ADDRESS))?;
    let mut args = vec![
        "--format=custom".to_owned(),
        // Never wait to be asked for a password at a screen nobody is at, as a scheduled task has
        // none.
        "--no-password".to_owned(),
        "--file".to_owned(),
        request.file.clone(),
    ];
    args.extend(
        request
            .tables
            .iter()
            .map(|table| format!("--table={table}")),
    );
    args.extend(arguments_of(&connection));
    Ok(Program {
        command: request
            .program
            .clone()
            .unwrap_or_else(|| "pg_dump".to_owned()),
        args,
        env: environment_of(&connection),
    })
}

/// The last of what a program said, which is where it says why.
#[must_use]
pub fn last_lines_of(said: &str) -> String {
    let lines: Vec<&str> = said
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(3)..].join(" ")
}

/// How a program that did not end in success is said to have ended.
#[must_use]
pub fn ending_of(name: &str, ended: &Ended) -> String {
    let code = ended
        .code
        .map_or_else(|| "no exit code".to_owned(), |code| code.to_string());
    let said = last_lines_of(&ended.said);
    if said.is_empty() {
        format!("{name} ended with {code}.")
    } else {
        format!("{name} ended with {code}: {said}")
    }
}

/// Has `pg_dump` write the tables `request` names of the database it gives the address of to its
/// file.
///
/// # Errors
///
/// `PgDump.AddressNotUnderstood` where the address is not one, `PgDump.NotRun` where there is no
/// `pg_dump` to run, and `PgDump.Failed` where `pg_dump` ended in failure, with what it said.
pub async fn run_pg_dump(request: &PgDumpRequest, run: &dyn RunProgram) -> Result<(), Refused> {
    let program = pg_dump_program(request)?;
    let ended = run.run(&program).await.map_err(|failure| {
        // A path that has no program at it is most often the folder the program is in, which a
        // computer says no more of than that there is none there.
        let hint = if request.program.is_some() {
            " PG_DUMP_PATH has to name the file, as C:\\Program Files\\PostgreSQL\\<version>\\bin\\pg_dump.exe, and not the folder it is in."
        } else {
            ""
        };
        Refused::new(
            "PgDump.NotRun",
            format!("pg_dump could not be run: {failure}{hint}"),
        )
    })?;
    if ended.code == Some(0) {
        Ok(())
    } else {
        Err(Refused::new("PgDump.Failed", ending_of("pg_dump", &ended)))
    }
}
