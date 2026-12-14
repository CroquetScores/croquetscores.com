//! `npm run db:rebuild-read-models -- --minutes 20`: makes every read model again from every event
//! kept, in one transaction, so that a rebuild that fails leaves them as they were
//! (`rebuild_read_models_cli.feature`), as `scripts/rebuild-read-models.mjs` does for the
//! TypeScript site. Database access is turned off while it runs, and on again when it is done.
//! Whatever `DATABASE_URL` names is rebuilt, and nothing is asked first.
//!
//! It goes through the application the site is put together as, rather than putting the read
//! models together a second time here: a list kept in two places is a read model one of them
//! forgets, and the rebuild would then leave it as it was and say nothing.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::rebuild_read_models::{RebuildProgress, Rebuilding};
use croquetscores_infrastructure::rebuild_read_models_cli::{ScriptWorld, run_rebuild_read_models};
use croquetscores_web::server::{Application, build_application};

#[path = "support/mod.rs"]
mod support;

struct Computer;

#[async_trait]
impl ScriptWorld for Computer {
    fn now(&self) -> ReadOnlyDate {
        support::now()
    }

    async fn wait(&self, duration: Duration) {
        tokio::time::sleep(duration).await;
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

// The application's own rebuild, as the script asks it.
struct OfTheApplication<'a>(&'a Application);

#[async_trait]
impl Rebuilding for OfTheApplication<'_> {
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        self.0.rebuild_read_models(progress).await
    }
}

fn main() -> ExitCode {
    let config = match support::settings() {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("The rebuild could not start: {refusal}");
            return ExitCode::FAILURE;
        }
    };
    support::runtime().block_on(async {
        let application = match build_application(config) {
            Ok(application) => application,
            Err(failure) => {
                eprintln!("The rebuild could not start: {failure}");
                return ExitCode::FAILURE;
            }
        };
        let ran = run_rebuild_read_models(
            &support::arguments(),
            application.database_access.as_ref(),
            &OfTheApplication(&application),
            &Computer,
        )
        .await;
        application.pool.close().await;
        match ran {
            Ok(exit) => support::exit_code(exit),
            Err(failure) => {
                eprintln!(
                    "Database access could not be turned off, so nothing was rebuilt: {failure}"
                );
                ExitCode::FAILURE
            }
        }
    })
}
