//! `npm run db:access -- off --minutes 30`, `-- change --from-now 45` and `-- on`: turns the site's
//! database access off for maintenance, moves when it is expected back, and turns it on again
//! (`database_access_cli.feature`), as `scripts/database-access.mjs` does for the TypeScript site.
//!
//! It writes the switch the running site reads, and nothing else: it does not stop the site and
//! does not touch the database, so it works whether the database is there or not.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;
use std::sync::Arc;

use croquetscores_infrastructure::config::DEFAULT_DATABASE_ACCESS_FILE;
use croquetscores_infrastructure::database_access_cli::run_database_access;
use croquetscores_infrastructure::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::maintenance::Exit;

#[path = "support/mod.rs"]
mod support;

fn main() -> ExitCode {
    // The site's own folder's where it is not absolute, as the site reads it, whichever folder
    // this is run from.
    let file = support::setting("DATABASE_ACCESS_FILE")
        .unwrap_or_else(|| DEFAULT_DATABASE_ACCESS_FILE.to_owned());
    let access = FileDatabaseAccess::new(FileDatabaseAccessOptions {
        path: support::repository_root().join(file),
        now: Arc::new(support::now),
        log: Arc::new(|fault: &str| eprintln!("{fault}")),
        read_file: None,
    });
    let outcome = support::runtime().block_on(run_database_access(
        &support::arguments(),
        &access,
        &support::now,
    ));
    match outcome {
        Ok(outcome) => {
            if outcome.exit == Exit::Success {
                println!("{}", outcome.said);
            } else {
                eprintln!("{}", outcome.said);
            }
            support::exit_code(outcome.exit)
        }
        Err(failure) => {
            eprintln!("The switch could not be changed: {failure}");
            ExitCode::FAILURE
        }
    }
}
