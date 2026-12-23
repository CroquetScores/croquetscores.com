//! What a failed request is answered with, in `serving/errors.rs`: what a failed request is logged
//! and reported as.

use crate::alerts::database_outage::Log;
use axum::http::{Extensions, Method};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::logs::server_log::Severity;
use serde_json::{Map, Value, json};
use std::fmt;
use std::sync::Arc;

/// The request the site failed on, as the administrator is told of it.
#[derive(Debug, Clone, Copy)]
pub struct FailedRequest<'a> {
    /// How it asked.
    pub method: &'a Method,
    /// The address it asked, without its query, which may hold what a reader typed.
    pub path: &'a str,
    /// The moment it arrived ([`RequestedAt`]) and the website it was served as ([`Placed`]),
    /// where each is known.
    pub extensions: &'a Extensions,
}

/// What tells the administrator of a request the site failed on. Its telling is the error
/// report's own (`error_report.feature`); what the mapping asks of it is only this.
pub trait ErrorReport: Send + Sync + 'static {
    /// Tells the administrator that the site failed on `failed`, under `reference`, logging to
    /// `log` whatever goes wrong. Does not wait, so that a slow mail provider cannot hold up the
    /// answer the reader is owed.
    fn tell(&self, failed: &FailedRequest<'_>, reference: &str, log: Arc<dyn Log>);
}

/// Where the web tier writes what it says of the requests it answers: the server's logger, which
/// writes a line for each ([`ServerLogger`]), unless a scenario keeps them.
pub trait Logger: Send + Sync + 'static {
    /// Writes `message` at `severity`, with `details` for whoever reads the log to look into it by.
    fn write(&self, severity: Severity, message: &str, details: Value);
}

/// The server's logger, which is `tracing` (`log_lines.rs`). The details are carried whole
/// under `details`, since a field of a line is named when it is written, and what a failure
/// carries is known only when it fails.
///
/// The failure's code and the reason it was refused for, where it has them, are written as fields
/// of the line's own as well, under `err`, so that a line can be found by them (google.feature)
/// without the details being read.
#[derive(Debug, Clone, Copy, Default)]
pub struct ServerLogger;

impl Logger for ServerLogger {
    fn write(&self, severity: Severity, message: &str, details: Value) {
        let named = |name: &str| {
            details
                .get("err")
                .and_then(|err| err.get(name))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let (code, reason) = (named("code"), named("reason"));
        let (code, reason) = (code.as_deref(), reason.as_deref());
        let details = details.to_string();
        match severity {
            Severity::Trace => {
                tracing::trace!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Debug => {
                tracing::debug!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Info => {
                tracing::info!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Warn => {
                tracing::warn!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            // `tracing` has nothing above Error.
            Severity::Error | Severity::Fatal => {
                tracing::error!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
        }
    }
}

/// The log of one request: every line says which request it was about, so that what one request
/// logged can be found among the rest.
///
/// Its `Debug` writes out the request it names, and leaves out the logger, which has nothing to
/// show.
#[derive(Clone)]
pub struct RequestLog {
    pub(super) logger: Arc<dyn Logger>,
    pub(super) request: String,
}

impl fmt::Debug for RequestLog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequestLog")
            .field("request", &self.request)
            .finish_non_exhaustive()
    }
}

impl RequestLog {
    pub(super) fn write(&self, severity: Severity, message: &str, mut details: Map<String, Value>) {
        details.insert("reqId".to_owned(), Value::from(self.request.as_str()));
        self.logger.write(severity, message, Value::Object(details));
    }
}

impl Log for RequestLog {
    fn error(&self, failure: &Failure, message: &str) {
        self.write(
            Severity::Error,
            message,
            details([("err", written(failure))]),
        );
    }
}

pub(super) fn details<const N: usize>(fields: [(&str, Value); N]) -> Map<String, Value> {
    fields
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

// A failure as the log writes it: what it says, and what each failure that caused it says, since
// a refusal's message alone seldom says what the driver beneath it failed with.
pub(super) fn written(failure: &Failure) -> Value {
    let mut causes = Vec::new();
    let mut cause = failure.source();
    while let Some(each) = cause {
        causes.push(Value::from(each.to_string()));
        cause = each.source();
    }
    json!({ "message": failure.to_string(), "causes": causes })
}
