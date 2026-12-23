//! `npm run email:tournaments-added`: reads the tournaments of croquetscores.com and
//! gateballscores.com created in the last 24 hours, and emails the list to
//! `ADMINISTRATOR_EMAIL_ADDRESS` (`cli/tournaments_added.feature`). Cron runs it each Australian
//! morning, beside the summary of the log.
//!
//! The npm script runs this through cargo (`scripts/run-program.mjs`), and on the server it is run
//! by its own name from `src/target/release`, where a deploy puts it.

use std::process::ExitCode;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::cli::tournaments_added::{
    TournamentsAddedWorld, run_tournaments_added,
};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::tournaments::{TournamentAdded, Tournaments};
use croquetscores_web::serving::server::build_application;

#[path = "support/mod.rs"]
mod support;

struct Computer {
    administrator: String,
    now: ReadOnlyDate,
    sender: Arc<dyn EmailSender>,
    unit_of_work: Arc<UnitOfWork>,
    tournaments: Tournaments,
}

#[async_trait]
impl TournamentsAddedWorld for Computer {
    fn administrator(&self) -> String {
        self.administrator.clone()
    }

    fn now(&self) -> ReadOnlyDate {
        self.now
    }

    async fn read(
        &self,
        since: ReadOnlyDate,
        until: ReadOnlyDate,
    ) -> Result<Vec<TournamentAdded>, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| {
                self.tournaments
                    .added_between(since.to_millis(), until.to_millis())
            })
            .await
    }

    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        support::send(self.sender.as_ref(), &self.administrator, email).await
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    // What cannot be set up is said and ends the run. It cannot be emailed: the sender and the
    // address to send to come from the setup that failed.
    let could_not_start = |why: &dyn std::fmt::Display| {
        support::say("The list of the tournaments added could not start.");
        support::say(&format!("Why: {why}"));
        ExitCode::FAILURE
    };
    let config = match support::settings() {
        Ok(config) => config,
        Err(refusal) => return could_not_start(&refusal),
    };
    let sender = match support::email_sender(&config) {
        Ok(sender) => sender,
        Err(failure) => return could_not_start(&failure),
    };
    support::runtime().block_on(async {
        let application = match build_application(config) {
            Ok(application) => application,
            Err(failure) => return could_not_start(&failure),
        };
        let world = Computer {
            administrator: application.config.administrator_email_address.clone(),
            now: support::now(),
            sender,
            unit_of_work: Arc::clone(&application.unit_of_work),
            tournaments: Tournaments::new(Arc::clone(&application.unit_of_work)),
        };
        let exit = run_tournaments_added(&world).await;
        application.pool.close().await;
        support::exit_code(exit)
    })
}
