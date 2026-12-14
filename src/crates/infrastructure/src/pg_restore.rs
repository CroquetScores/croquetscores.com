//! Asking `pg_restore`, the program Postgres comes with, to put the data of a file `pg_dump` wrote
//! into a database (`pg_restore.feature`).
//!
//! What is asked of it is what the TypeScript site asks, argument for argument, so that either
//! site restores a file the other backed up in the same way.

use std::str::FromStr;

use croquetscores_domain::refused::Refused;

use crate::pg_dump::{Connection, Program, RunProgram, arguments_of, ending_of, environment_of};

/// What is asked of `pg_restore`.
#[derive(Clone, PartialEq, Eq)]
pub struct PgRestoreRequest {
    /// The address of the database the data is put into.
    pub address: String,
    /// The file `pg_dump` wrote.
    pub file: String,
    /// The program to run, as the computer finds it; `pg_restore` where there is none.
    pub program: Option<String>,
}

impl std::fmt::Debug for PgRestoreRequest {
    // The address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PgRestoreRequest")
            .field("file", &self.file)
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

/// Where `pg_restore` is, given where the settings say `pg_dump` is: the file of the same folder with
/// `pg_restore` for its name, so that one setting says where both are. Nothing where `pg_dump` is not
/// named, or the name is of something else, which leaves it to the computer to find `pg_restore` by
/// that name.
#[must_use]
pub fn pg_restore_program_for(pg_dump: Option<&str>) -> Option<String> {
    const PG_DUMP: &str = "pg_dump";
    let pg_dump = pg_dump?;
    // Either mark, whichever computer this is: the setting is written for the administrator's
    // computer, which need not be the one reading it.
    let name_at = pg_dump
        .rfind(['\\', '/'])
        .map_or(0, |separator| separator + 1);
    let (folder, file) = pg_dump.split_at(name_at);
    let after_the_name = file
        .get(..PG_DUMP.len())
        .filter(|start| start.eq_ignore_ascii_case(PG_DUMP))
        .map(|_| &file[PG_DUMP.len()..])?;
    // What follows the name is kept, as ".exe" is, whatever it is, as the TypeScript site keeps it:
    // a setting that names some other program beginning with pg_dump has the backup wrong before
    // it has the restore wrong, and is not this to put right.
    Some(format!("{folder}pg_restore{after_the_name}"))
}

/// What `request` is asked of `pg_restore` as: the data of the file and not its tables, since the
/// migrations have made them and the first of them refuses a database that already has the world
/// ranking players' (`restore_cli.feature`); no owners, since the user the file was made by is not
/// this database's; and to stop at the first thing that goes wrong, since a restore that goes on
/// past one has put some of the data in and called it done. The address as its parts, and the
/// password in the environment and not among the arguments.
///
/// # Errors
///
/// `PgRestore.AddressNotUnderstood` where the address is not one, which is not said.
pub fn pg_restore_program(request: &PgRestoreRequest) -> Result<Program, Refused> {
    let connection = Connection::from_str(&request.address).map_err(|_| {
        Refused::new(
            "PgRestore.AddressNotUnderstood",
            "The database is not named by an address Postgres reads.",
        )
    })?;
    let mut args = vec![
        "--data-only".to_owned(),
        "--no-owner".to_owned(),
        "--exit-on-error".to_owned(),
        "--no-password".to_owned(),
    ];
    args.extend(arguments_of(&connection));
    // Last, as pg_restore takes the file as what is left over.
    args.push(request.file.clone());
    Ok(Program {
        command: request
            .program
            .clone()
            .unwrap_or_else(|| "pg_restore".to_owned()),
        args,
        env: environment_of(&connection),
    })
}

/// Has `pg_restore` put the data of `request.file` into the tables of the database.
///
/// # Errors
///
/// `PgRestore.AddressNotUnderstood` where the address is not one, `PgRestore.NotRun` where there is
/// no `pg_restore` to run, and `PgRestore.Failed` where `pg_restore` ended in failure, with what it
/// said.
pub async fn run_pg_restore(
    request: &PgRestoreRequest,
    run: &dyn RunProgram,
) -> Result<(), Refused> {
    let program = pg_restore_program(request)?;
    let ended = run.run(&program).await.map_err(|failure| {
        Refused::new(
            "PgRestore.NotRun",
            format!("pg_restore could not be run: {failure}"),
        )
    })?;
    if ended.code == Some(0) {
        Ok(())
    } else {
        Err(Refused::new(
            "PgRestore.Failed",
            ending_of("pg_restore", &ended),
        ))
    }
}
