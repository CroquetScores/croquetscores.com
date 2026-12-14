//! `npm run summarise:log`: reads the last day of the server's log at Warn and more severe, has
//! Claude write a summary of it, and emails the summary to `ADMINISTRATOR_EMAIL_ADDRESS`
//! (`summarise_log_cli.feature`), as `scripts/summarise-log.mjs` does for the TypeScript site.
//! Cron runs it each Australian morning.
//!
//! `ANTHROPIC_API_KEY` is read here and not in the site's settings: the site never speaks to
//! Claude, so a setting it had to be given or refuse to start would be one more way for a site to
//! be down for a morning email. Without it the summary cannot be written, and the email says so.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::failure::Failure;
use croquetscores_application::server_log::{LogEntry, LogFilter, ServerLog};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::trim;
use croquetscores_infrastructure::backup_cli::EmailToSend;
use croquetscores_infrastructure::postgres_server_log::PostgresServerLog;
use croquetscores_infrastructure::summarise_log_cli::{SummaryWorld, run_summarise_log};
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_web::server::build_application;
use serde_json::Value;

#[path = "support/mod.rs"]
mod support;

// A morning email that waits for ever is no email.
const CLAUDE_WAIT: Duration = Duration::from_secs(120);

struct Computer {
    administrator: String,
    now: ReadOnlyDate,
    sender: Arc<dyn EmailSender>,
    unit_of_work: Arc<UnitOfWork>,
    log: PostgresServerLog,
    claude: reqwest::Client,
}

#[async_trait]
impl SummaryWorld for Computer {
    fn administrator(&self) -> String {
        self.administrator.clone()
    }

    fn now(&self) -> ReadOnlyDate {
        self.now
    }

    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure> {
        self.unit_of_work
            .in_transaction(|| self.log.read(filter))
            .await
    }

    async fn ask(&self, request: &Value) -> Result<Value, Failure> {
        let key = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
        let key = trim(&key);
        if key.is_empty() {
            return Err("ANTHROPIC_API_KEY is not set.".into());
        }
        let response = self
            .claude
            .post("https://api.anthropic.com/v1/messages")
            .header("content-type", "application/json")
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01")
            .body(request.to_string())
            .timeout(CLAUDE_WAIT)
            .send()
            .await?;
        let status = response.status();
        if !status.is_success() {
            // Claude says why in the body, and a limit reached and a key refused are told apart
            // only by it.
            let said: String = response
                .text()
                .await
                .unwrap_or_default()
                .chars()
                .take(300)
                .collect();
            let answered = format!("Claude answered {}. {said}", status.as_u16());
            return Err(trim(&answered).to_owned().into());
        }
        let answer: Value = serde_json::from_str(&response.text().await?)?;
        if !answer.get("content").is_some_and(Value::is_array) {
            return Err("Claude's answer was not of the shape expected.".into());
        }
        Ok(answer)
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
        support::say("The summary could not start.");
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
        let claude = match reqwest::Client::builder().build() {
            Ok(claude) => claude,
            Err(failure) => return could_not_start(&failure),
        };
        let world = Computer {
            administrator: application.config.administrator_email_address.clone(),
            now: support::now(),
            sender,
            unit_of_work: Arc::clone(&application.unit_of_work),
            log: PostgresServerLog::new(Arc::clone(&application.unit_of_work)),
            claude,
        };
        let exit = run_summarise_log(&world).await;
        application.pool.close().await;
        support::exit_code(exit)
    })
}
