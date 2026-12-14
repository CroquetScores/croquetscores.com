//! `npm run export:tournaments -- --folder ../croquet-scores-data`: writes the public tournaments
//! of croquetscores.com and gateballscores.com to the folder, one JSON file each, and stages,
//! commits and pushes what it changed, then emails `ADMINISTRATOR_EMAIL_ADDRESS` if anything failed
//! (`export_tournaments_cli.feature`), as `scripts/export-tournaments.mjs` does for the TypeScript
//! site. Run from cron on the server every hour.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_infrastructure::backup_cli::EmailToSend;
use croquetscores_infrastructure::export_tournaments_cli::{
    ExportSettings, ExportWorld, GitEnded, run_export_tournaments,
};
use croquetscores_infrastructure::maintenance::Exit;
use croquetscores_web::server::{
    build_application, give_the_export_its_operations, give_the_site_its_operations,
};

#[path = "support/mod.rs"]
mod support;

struct Computer {
    administrator: String,
    sender: Arc<dyn EmailSender>,
    mediator: Mediator,
}

#[async_trait]
impl ExportWorld for Computer {
    // On a thread of its own, since a pull or a push can take minutes and the runtime's own threads
    // are not to be held for it. What git is given is written on another again, while what it says
    // is read, so that git filling one pipe while the other is still being written cannot leave
    // each waiting on the other.
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded> {
        let folder = folder.to_owned();
        let args: Vec<String> = args.iter().map(|&arg| arg.to_owned()).collect();
        let input = input.unwrap_or_default().to_owned();
        let ended = tokio::task::spawn_blocking(move || {
            let mut git = Command::new("git")
                .args(&args)
                .current_dir(folder)
                // A name is a file's and never a pattern, whatever characters it has.
                .env("GIT_LITERAL_PATHSPECS", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let writing = git.stdin.take().map(|mut stdin| {
                std::thread::spawn(move || {
                    // Git may end before it has read what it was given, which is not a failure of
                    // ours: its own exit says how it went.
                    let _ = stdin.write_all(input.as_bytes());
                })
            });
            let ended = git.wait_with_output();
            if let Some(writing) = writing {
                let _ = writing.join();
            }
            ended
        })
        .await
        .map_err(std::io::Error::other)??;
        Ok(GitEnded {
            code: ended.status.code().unwrap_or(1),
            said: String::from_utf8_lossy(&ended.stdout).into_owned(),
            complaint: String::from_utf8_lossy(&ended.stderr).into_owned(),
        })
    }

    fn mediator(&self) -> &Mediator {
        &self.mediator
    }

    fn write(&self, path: &Path, text: &str) -> std::io::Result<()> {
        std::fs::write(path, text)
    }

    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        support::send(self.sender.as_ref(), &self.administrator, email).await
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

// Whatever the script did not foresee is still told to the administrator: a failure nobody hears
// of is a run that quietly stopped.
async fn tell_of_the_unforeseen(world: &Computer, why: &str) {
    support::say("The export failed.");
    support::say(&format!("Why: {why}"));
    let email = EmailToSend {
        to: world.administrator.clone(),
        subject: "WARNING: Croquet Scores tournament export FAILED".to_owned(),
        body:
            "<p>The export failed in a way it did not expect. The log on the server says why.</p>"
                .to_owned(),
    };
    if world.send(&email).await.is_err() {
        support::say("The administrator could not be told.");
    }
}

async fn export(world: &Computer, settings: &ExportSettings) -> Exit {
    // A query that panics is the one failure the script does not answer itself, as its feature
    // says, so it is caught here and told as the TypeScript script tells what it throws.
    let args = support::arguments();
    let run = std::panic::AssertUnwindSafe(run_export_tournaments(&args, settings, world));
    match futures_util::FutureExt::catch_unwind(run).await {
        Ok(exit) => exit,
        Err(panic) => {
            let why = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|why| (*why).to_owned()))
                .unwrap_or_else(|| "something it did not expect".to_owned());
            tell_of_the_unforeseen(world, &why).await;
            Exit::Failure
        }
    }
}

fn main() -> ExitCode {
    // What cannot be set up is said and ends the run. It cannot be emailed: the sender and the
    // address to send to come from the settings that could not be read.
    let config = match support::settings() {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("The export could not start: {refusal}");
            return ExitCode::FAILURE;
        }
    };
    let sender = match support::email_sender(&config) {
        Ok(sender) => sender,
        Err(failure) => {
            eprintln!("The export could not start: {failure}");
            return ExitCode::FAILURE;
        }
    };
    let settings = ExportSettings {
        administrator: config.administrator_email_address.clone(),
        working_folder: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    let runtime = support::runtime();
    // Made within the runtime, since the pool it opens is tokio's.
    let ended = runtime.block_on(async {
        // Once there is a sender and an address to send to, a run that cannot be put together is
        // told to the administrator as well, as the TypeScript script tells whatever it throws.
        let mut world = Computer {
            administrator: settings.administrator.clone(),
            sender,
            mediator: Mediator::default(),
        };
        let mut application = match build_application(config) {
            Ok(application) => application,
            Err(failure) => {
                tell_of_the_unforeseen(&world, &failure.to_string()).await;
                return Exit::Failure;
            }
        };
        if let Err(refused) = give_the_site_its_operations(&mut application)
            .and_then(|()| give_the_export_its_operations(&mut application))
        {
            tell_of_the_unforeseen(&world, &refused.to_string()).await;
            return Exit::Failure;
        }
        let pool = application.pool.clone();
        world.mediator = application.mediator;
        let exit = export(&world, &settings).await;
        pool.close().await;
        exit
    });
    support::exit_code(ended)
}
