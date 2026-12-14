//! `npm run db:restore -- <database name> <dump file>`: makes a database of that name on the
//! Postgres `DATABASE_URL` names, makes the website's tables in it, and puts into them the data of a
//! file the backup wrote (`restore_cli.feature`), as `scripts/restore.mjs` does for the TypeScript
//! site. Refuses a name that is already a database.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::migrate::migrations_directory;
use croquetscores_infrastructure::pg_dump::ProgramOfTheComputer;
use croquetscores_infrastructure::pg_restore::{PgRestoreRequest, run_pg_restore};
use croquetscores_infrastructure::restore_cli::{
    RestoreAsked, RestoreSettings, RestoreWorld, make_tables_by_migrating, run_restore,
};

#[path = "support/mod.rs"]
mod support;

struct Computer;

#[async_trait]
impl RestoreWorld for Computer {
    async fn make_tables(&self, address: &str) -> Result<(), Failure> {
        make_tables_by_migrating(address, &migrations_directory()).await
    }

    async fn restore(&self, asked: &RestoreAsked) -> Result<(), Failure> {
        let request = PgRestoreRequest {
            address: asked.address.clone(),
            file: asked.file.clone(),
            program: asked.program.clone(),
        };
        run_pg_restore(&request, &ProgramOfTheComputer)
            .await
            .map_err(Failure::from)
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    let settings = RestoreSettings {
        database_url: support::setting("DATABASE_URL"),
        pg_dump_path: support::setting("PG_DUMP_PATH"),
    };
    let exit =
        support::runtime().block_on(run_restore(&support::arguments(), &settings, &Computer));
    support::exit_code(exit)
}
