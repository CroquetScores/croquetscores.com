//! The server's log, as an administrator reads it. What writes it is not the application's: the
//! server's logger does, outside any request, and what keeps it is the journal of the machine the
//! server runs on, which keeps it for as long as it keeps it. The application only reads.

use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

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
    /// Which entry it is, as whatever keeps the log names it, and no other.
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

/// Where in the log the entries are read from, so that it can be read a page at a time. An entry is
/// named by its id, as it was read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Starting {
    /// The newest entries.
    #[default]
    AtTheNewest,
    /// The entries older than the one named, the nearest it first.
    Before(String),
    /// The entries newer than the one named: the nearest it, though read back newest first, as
    /// every reading is.
    After(String),
}

/// What to narrow the entries read to. Nothing is left out for being absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFilter {
    /// This severity and every more severe one.
    pub severity: Option<Severity>,
    /// Text to find in what an entry says or anything else it carried, in any case. Not a pattern:
    /// a percent sign is a percent sign.
    pub mentioning: Option<String>,
    /// Only entries written at this moment or after it.
    pub since: Option<ReadOnlyDate>,
    /// Only entries written before this moment, and not at it.
    pub until: Option<ReadOnlyDate>,
    /// Where in the log they are read from.
    pub starting: Starting,
    /// No more than this many entries, the newest.
    pub limit: u32,
}

/// Where the server's log is read from. Nothing is removed from it through here: what keeps it
/// decides how long it is kept.
#[async_trait]
pub trait ServerLog: Send + Sync + 'static {
    /// The entries that match, the newest first.
    ///
    /// # Errors
    ///
    /// Where the log cannot be read, whatever the reason.
    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure>;
}
