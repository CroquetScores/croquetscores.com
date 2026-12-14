//! `npm run db:backup`: has `pg_dump` write the events, the accounts' keys and the world ranking
//! players of the website's database (`WEBSITE_DATABASE_URL`, which is only read) to a file of
//! `DATABASE_BACKUP_FOLDER`, named for the moment it began, and emails
//! `ADMINISTRATOR_EMAIL_ADDRESS` how it went (`backup_cli.feature`), as `scripts/backup.mjs` does
//! for the TypeScript site. Run from a scheduled task on the administrator's own computer.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::backup_cli::{
    BackupSettings, BackupWorld, DumpAsked, EmailToSend, run_backup,
};
use croquetscores_infrastructure::pg_dump::{PgDumpRequest, ProgramOfTheComputer, run_pg_dump};

#[path = "support/mod.rs"]
mod support;

struct Computer {
    administrator: String,
    sender: Arc<dyn EmailSender>,
}

#[async_trait]
impl BackupWorld for Computer {
    async fn dump(&self, asked: &DumpAsked) -> Result<(), Failure> {
        let request = PgDumpRequest {
            address: asked.database.clone(),
            file: asked.file.clone(),
            tables: asked.tables.clone(),
            program: asked.program.clone(),
        };
        Ok(run_pg_dump(&request, &ProgramOfTheComputer).await?)
    }

    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        support::send(self.sender.as_ref(), &self.administrator, email).await
    }

    fn now(&self) -> ReadOnlyDate {
        support::now()
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    // What cannot be set up is said and ends the run. It cannot be emailed: the sender and the
    // address to send to come from the settings that could not be read.
    let config = match support::settings() {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("The backup could not start: {refusal}");
            return ExitCode::FAILURE;
        }
    };
    let sender = match support::email_sender(&config) {
        Ok(sender) => sender,
        Err(failure) => {
            eprintln!("The backup could not start: {failure}");
            return ExitCode::FAILURE;
        }
    };
    let settings = BackupSettings {
        administrator: config.administrator_email_address.clone(),
        website_database: config.website_database_url.clone(),
        folder: config.database_backup_folder.clone(),
        program: config.pg_dump_path.clone(),
    };
    let world = Computer {
        administrator: config.administrator_email_address,
        sender,
    };
    support::exit_code(support::runtime().block_on(run_backup(
        &support::arguments(),
        &settings,
        &world,
    )))
}
