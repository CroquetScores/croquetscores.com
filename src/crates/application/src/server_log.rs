//! The server's log, kept for an administrator to read. What writes it is not the application's:
//! the server's logger does, outside any request.

use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::Failure;

/// The severities the log writes in, from the least severe to the most, so that "this and more
/// severe" is a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// The finest detail.
    Trace,
    /// What a developer looks at.
    Debug,
    /// What happened in the ordinary course.
    Info,
    /// What may become a problem.
    Warn,
    /// What went wrong.
    Error,
    /// What stopped the server.
    Fatal,
}

impl Severity {
    /// The name the log gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Trace => "Trace",
            Self::Debug => "Debug",
            Self::Info => "Info",
            Self::Warn => "Warn",
            Self::Error => "Error",
            Self::Fatal => "Fatal",
        }
    }
}

/// What a name that is not one of a severity, as the log names them, is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotASeverity;

impl fmt::Display for NotASeverity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The name is not one the log gives a severity.")
    }
}

impl std::error::Error for NotASeverity {}

impl FromStr for Severity {
    type Err = NotASeverity;

    /// The severity `written` names, as the log names them, in that case.
    ///
    /// # Errors
    ///
    /// `NotASeverity` where it names none.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        [
            Self::Trace,
            Self::Debug,
            Self::Info,
            Self::Warn,
            Self::Error,
            Self::Fatal,
        ]
        .into_iter()
        .find(|severity| severity.name() == written)
        .ok_or(NotASeverity)
    }
}

/// One line of the server's log, as it was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// Which entry it is, in the order they were kept.
    pub id: String,
    /// When the line was written.
    pub written_at: ReadOnlyDate,
    /// How severe it was.
    pub severity: Severity,
    /// What it said.
    pub message: String,
    /// The whole line, as an object, whatever it carried.
    pub details: serde_json::Value,
}

/// What to narrow the entries read to. Nothing is left out for being absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFilter {
    /// This severity and every more severe one.
    pub severity: Option<Severity>,
    /// Text to find in what an entry says or anything else it carried, in any case. Not a pattern:
    /// a percent sign is a percent sign.
    pub mentioning: Option<String>,
    /// No more than this many entries, the newest.
    pub limit: u32,
}

/// Where the server's log is kept for an administrator to read.
#[async_trait]
pub trait ServerLog: Send + Sync + 'static {
    /// The entries that match, the newest first.
    ///
    /// # Errors
    ///
    /// The log's own failure.
    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure>;

    /// Removes every entry written before `moment`, and answers how many that was. An entry
    /// written at exactly `moment` is kept.
    ///
    /// # Errors
    ///
    /// The log's own failure.
    async fn remove_before(&self, moment: ReadOnlyDate) -> Result<u64, Failure>;
}
