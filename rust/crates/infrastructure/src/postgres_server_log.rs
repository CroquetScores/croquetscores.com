//! The server's log, read from the table the server's logger writes it to, in the transaction of the
//! request being served.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::server_log::{LogEntry, LogFilter, ServerLog, Severity};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

/// The number the log writes a severity in, which is what the table holds so that "this and more
/// severe" is a comparison.
#[must_use]
pub fn level_of(severity: Severity) -> i16 {
    match severity {
        Severity::Trace => 10,
        Severity::Debug => 20,
        Severity::Info => 30,
        Severity::Warn => 40,
        Severity::Error => 50,
        Severity::Fatal => 60,
    }
}

/// The severity a number is written in. A number the log does not write in is read as the nearest
/// below it, so that a line from a newer logger is still shown rather than lost.
#[must_use]
pub fn severity_of(level: i16) -> Severity {
    [
        Severity::Fatal,
        Severity::Error,
        Severity::Warn,
        Severity::Info,
        Severity::Debug,
    ]
    .into_iter()
    .find(|severity| level_of(*severity) <= level)
    .unwrap_or(Severity::Trace)
}

/// The log, on the connection of the request being served.
#[derive(Debug)]
pub struct PostgresServerLog {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresServerLog {
    /// The log over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// What is typed, with a backslash, a percent sign and an underscore escaped so that `like` looks for
// them and not for a pattern.
fn literally(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for each in text.chars() {
        if matches!(each, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    escaped
}

#[async_trait]
impl ServerLog for PostgresServerLog {
    // The text is looked for in the message and in the whole line, since the message is also in the
    // line but only as JSON writes it, with its quotes escaped. When an entry was written is asked
    // for in milliseconds, which is as fine as a moment is, and cut rather than rounded, so that an
    // entry is never read as written after the moment it was.
    /// The entries that match, the newest first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure> {
        let rows = sqlx::query(
            "select kept, floor(extract(epoch from written_at) * 1000)::bigint as written_ms, severity, message, details
               from server_log
              where severity >= $1
                and ($2::text is null
                     or message ilike '%' || $2 || '%' escape '\\'
                     or details::text ilike '%' || $2 || '%' escape '\\')
              order by written_at desc, kept desc
              limit $3",
        )
        .bind(filter.severity.map_or(0, level_of))
        .bind(filter.mentioning.as_deref().map(literally))
        .bind(i64::from(filter.limit))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(|row| {
                let kept: i64 = row.try_get("kept")?;
                let written_ms: i64 = row.try_get("written_ms")?;
                let level: i16 = row.try_get("severity")?;
                Ok(LogEntry {
                    id: kept.to_string(),
                    written_at: ReadOnlyDate::from_millis(written_ms)?,
                    severity: severity_of(level),
                    message: row.try_get("message")?,
                    details: row.try_get("details")?,
                })
            })
            .collect()
    }

    /// Removes every entry written before `moment`, and answers how many that was.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn remove_before(&self, moment: ReadOnlyDate) -> Result<u64, Failure> {
        let removed =
            sqlx::query("delete from server_log where written_at < to_timestamp($1 / 1000.0)")
                .bind(moment.to_millis())
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        Ok(removed.rows_affected())
    }
}
