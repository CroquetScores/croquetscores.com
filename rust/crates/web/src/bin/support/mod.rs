//! What the administrator's programs that need the site's settings or its application share: the
//! settings, the clock, the sending of an email to the administrator, and how a program ends.
//! Included by each program as a module of its own, and not put in the crate, since it is how a
//! program is started and not something the site or a scenario asks for. The programs that need
//! neither are the infrastructure crate's (`croquetscores-restore` and the rest).

// Each program uses some of this and not all of it.
#![allow(dead_code)]

use std::collections::HashMap;
use std::process::ExitCode;
use std::sync::Arc;

use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::backup_cli::EmailToSend;
use croquetscores_infrastructure::config::{Config, load_config};
use croquetscores_infrastructure::file_email_sender::FileEmailSender;
use croquetscores_infrastructure::maintenance::Exit;
use croquetscores_infrastructure::smtp_email_sender::SmtpEmailSender;
use croquetscores_web::server::repository_root;

/// The settings the site would be started with, read from the environment alone, as the site
/// reads them (`site.rs`). No `.env` is read here: the npm scripts still run the TypeScript
/// scripts, which read it themselves, and when they are pointed at these programs they will read
/// it for them with `node --env-file-if-exists=.env`, as `npm run dev:rust` does for the site, so
/// cron and the scheduled task run them through npm and not by their own names. A program
/// is refused where the site would be, as the TypeScript scripts are, since they are run with the
/// site's own settings.
///
/// # Errors
///
/// Every setting that is missing or not understood, as the site says them.
pub fn settings() -> Result<Config, Failure> {
    // A setting that is not text is left out, and so is missing to the loader, which says so.
    let settings: HashMap<String, String> = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect();
    Ok(load_config(&settings)?)
}

/// The moment the machine's clock reads.
pub fn now() -> ReadOnlyDate {
    ReadOnlyDate::from_millis(jiff::Timestamp::now().as_millisecond())
        .expect("Every moment the machine's clock reads is one the site can hold.")
}

/// Says a line to whoever ran the program.
pub fn say(line: &str) {
    println!("{line}");
}

/// The arguments the program was given, after its own name.
pub fn arguments() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// The ending a script's verdict is told to whatever started it as.
pub fn exit_code(exit: Exit) -> ExitCode {
    match exit {
        Exit::Success => ExitCode::SUCCESS,
        Exit::Failure => ExitCode::FAILURE,
    }
}

/// A runtime for one program, on as many threads as the machine has, as the site is run.
pub fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("A runtime can be built wherever the program can run.")
}

/// What sends the program's emails, chosen as the site chooses its own (`site.rs`): the mail
/// server where the settings name one, and otherwise a file in the repository's own folder for
/// them.
///
/// # Errors
///
/// Where the mail server cannot be sent to as the settings name it.
pub fn email_sender(config: &Config) -> Result<Arc<dyn EmailSender>, Failure> {
    Ok(match &config.smtp {
        Some(smtp) => Arc::new(SmtpEmailSender::new(smtp.clone())?),
        None => Arc::new(FileEmailSender::new(
            config
                .test_email_folder
                .clone()
                .unwrap_or_else(|| repository_root().join("temp").join("emails")),
        )),
    })
}

/// Sends a script's email, from the administrator's address, as the TypeScript scripts send theirs,
/// dated now.
///
/// # Errors
///
/// Where the sender cannot send it.
pub async fn send(
    sender: &dyn EmailSender,
    administrator: &str,
    email: &EmailToSend,
) -> Result<(), Failure> {
    sender
        .send(
            OutgoingEmail {
                to: email.to.clone(),
                from: administrator.to_owned(),
                reply_to: None,
                subject: email.subject.clone(),
                body: email.body.clone(),
            },
            now(),
        )
        .await
}
