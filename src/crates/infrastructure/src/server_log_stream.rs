//! Copies the server's log into the database as it is written, for an administrator to read
//! (`postgres_server_log.feature`).
//!
//! It is what the logger writes to. A line goes to the file first, as it always did and before
//! anything else is done with it, so what the file holds is the logger's output exactly, whether
//! or not the database is there. Keeping a copy is then a convenience that may fail without
//! anything else noticing.
//!
//! A line is read as the TypeScript site's logger writes one, which is how the Rust port's writes
//! one too (`log_lines`): an object on a line of its own, with `level`, `time` and `msg`. What is
//! kept of it is what the TypeScript site keeps, so that either site's entries are in the one
//! table and read by either.
//!
//! Whatever installs it under the server's logger has to keep the database driver's own lines
//! about the statements this makes from being written back to it: the driver says a slow statement
//! at Warn, and a database that stays slow would then have every batch make the next.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::is_whitespace;
use serde_json::{Map, Value};
use sqlx::PgPool;
use tokio::runtime::Handle;

use crate::postgres_server_log::level_of;

/// Where the log goes first, which is where it has always gone.
pub trait LogFile: Send + Sync {
    /// Takes a line as the logger wrote it, whole, its ending too.
    fn write(&self, line: &str);
}

/// A line as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRow {
    /// When the line was written.
    pub written_at: ReadOnlyDate,
    /// How severe it was, in the number the log writes a severity in.
    pub level: i16,
    /// What it said.
    pub message: String,
    /// The whole line, as JSON.
    pub details: String,
}

/// The table the log is kept in. Not the unit of work: a line is written outside any request, and
/// one connection serves the whole batch.
#[async_trait]
pub trait LogTable: Send + Sync {
    /// Keeps `rows`, in the order they are in.
    async fn keep(&self, rows: &[LogRow]) -> Result<(), Failure>;

    /// Removes every entry written before `moment`.
    async fn remove_before(&self, moment: ReadOnlyDate) -> Result<(), Failure>;
}

/// The table, in Postgres.
#[derive(Debug, Clone)]
pub struct PostgresLogTable {
    pool: PgPool,
}

impl PostgresLogTable {
    /// The table in the database `pool` connects to.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LogTable for PostgresLogTable {
    // One statement for the whole batch. The rows are kept in the order they were written, which
    // is the order entries written at the same moment are read back in, so the order is asked for
    // rather than left to how the lists happen to be read.
    async fn keep(&self, rows: &[LogRow]) -> Result<(), Failure> {
        let written: Vec<i64> = rows.iter().map(|row| row.written_at.to_millis()).collect();
        let levels: Vec<i16> = rows.iter().map(|row| row.level).collect();
        let messages: Vec<&str> = rows.iter().map(|row| row.message.as_str()).collect();
        let details: Vec<&str> = rows.iter().map(|row| row.details.as_str()).collect();
        sqlx::query(
            "insert into server_log (written_at, severity, message, details)
             select to_timestamp(line.written_ms / 1000.0), line.severity, line.message,
                    line.details::jsonb
               from unnest($1::bigint[], $2::smallint[], $3::text[], $4::text[])
                    with ordinality as line (written_ms, severity, message, details, place)
              order by line.place",
        )
        .bind(written)
        .bind(levels)
        .bind(messages)
        .bind(details)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn remove_before(&self, moment: ReadOnlyDate) -> Result<(), Failure> {
        sqlx::query("delete from server_log where written_at < to_timestamp($1 / 1000.0)")
            .bind(moment.to_millis())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// Where the time comes from, which decides when old entries are removed.
pub type Clock = Arc<dyn Fn() -> ReadOnlyDate + Send + Sync>;

/// Where a failure to keep the log is said.
pub type Complaint = Arc<dyn Fn(&str) + Send + Sync>;

/// What a stream is made with.
#[derive(Clone)]
pub struct ServerLogStreamOptions {
    /// The file, or whatever the logger wrote to before this.
    pub file: Arc<dyn LogFile>,
    /// The table the copy is kept in.
    pub table: Arc<dyn LogTable>,
    /// Where the time comes from.
    pub now: Clock,
    /// The severity below which a line is not kept, though the file still has it. With none, every
    /// line is kept. The site gives Warn, since the table is read for what went wrong and a line
    /// for every request would fill it.
    pub keep_from: Option<Severity>,
    /// Where a failure to keep the log is said. Standard error, with none.
    pub complain: Option<Complaint>,
}

impl std::fmt::Debug for ServerLogStreamOptions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ServerLogStreamOptions")
            .field("keep_from", &self.keep_from)
            .finish_non_exhaustive()
    }
}

const A_SECOND: Duration = Duration::from_secs(1);
const AN_HOUR: i64 = 60 * 60 * 1000;
const SEVEN_DAYS: i64 = 7 * 24 * AN_HOUR;
// What may wait to be kept. Past this a line is let go, still in the file, rather than growing
// memory against a burst or a database that is slow.
const MOST_WAITING: usize = 10_000;
// The moments furthest from 1970 that a time in milliseconds can name, as the TypeScript site's
// dates have it. A time beyond them is no time, and the line is kept as written now.
const LAST_MILLISECOND: f64 = 8.64e15;

// A link a reader was sent carries a signature that lets whoever holds it act as the reader, so it
// is not kept where an administrator reads it: what follows `link=` in an address is left out, up
// to the next setting of the address, a space, or the quotation mark that ends what the address
// was written in. Looked for once along the text, so that a line of many links takes no longer to
// clean than its length.
fn without_links(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    // Where the text not yet copied begins.
    let mut copied = 0;
    for (at, _) in text.match_indices("link=") {
        if at < copied + 1 || !matches!(text.as_bytes()[at - 1], b'?' | b'&') {
            continue;
        }
        let after = at + "link=".len();
        kept.push_str(&text[copied..after]);
        kept.push_str("[removed]");
        copied = text[after..]
            .find(|each: char| each == '&' || each == '"' || is_whitespace(each))
            .map_or(text.len(), |end| after + end);
    }
    kept.push_str(&text[copied..]);
    kept
}

// Postgres will not keep a null character in text, escaped or not.
fn without_secrets(text: &str) -> String {
    without_links(&text.replace('\0', ""))
}

// Cleaned value by value, as they are written, and not as the finished text: a backslash before
// the characters u0000 is a backslash and those characters, and cutting them out of the text would
// leave the backslash escaping the quote after it.
fn cleaned(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(without_secrets(text)),
        Value::Array(values) => Value::Array(values.iter().map(cleaned).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, value)| (name.clone(), cleaned(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[derive(Default)]
struct Waiting {
    rows: Vec<LogRow>,
    // Whether letting lines go has been said since the last were kept.
    said_letting_go: bool,
    // Whether something is waiting the second before it keeps what is waiting. Only it says it is
    // no longer, so that it is never stopped part of the way through keeping, which would lose the
    // lines it had taken.
    timer_asleep: bool,
}

// Says the timer is no longer asleep however its waiting ends, woken or dropped with the runtime,
// so that a timer that never wakes does not leave every line after it for `flush` alone.
struct Woken(ServerLogStream);

impl Drop for Woken {
    fn drop(&mut self) {
        self.0.waiting().timer_asleep = false;
    }
}

struct Inner {
    options: ServerLogStreamOptions,
    waiting: Mutex<Waiting>,
    // Held while lines are being kept, so that one batch is kept after another and never beside
    // it. What it holds is when old entries were last removed, in milliseconds.
    keeping: tokio::sync::Mutex<Option<i64>>,
}

/// The stream the logger writes to. A copy of it is the same stream.
#[derive(Clone)]
pub struct ServerLogStream {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for ServerLogStream {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ServerLogStream")
            .finish_non_exhaustive()
    }
}

impl ServerLogStream {
    /// A stream with nothing waiting.
    #[must_use]
    pub fn new(options: ServerLogStreamOptions) -> Self {
        Self {
            inner: Arc::new(Inner {
                options,
                waiting: Mutex::new(Waiting::default()),
                keeping: tokio::sync::Mutex::new(None),
            }),
        }
    }

    // What is waiting. A lock left poisoned by a panic elsewhere is taken all the same: what it
    // holds is a list of lines, which is whole whenever it is let go of, and a logger that stopped
    // for it would be the copy stopping the server.
    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.inner
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Called by the logger with each line it writes, whole, line ending too.
    pub fn write(&self, line: &str) {
        self.inner.options.file.write(line);
        if let Err(failure) = self.wait_to_keep(line) {
            // Never let keeping a copy stop the logger.
            self.complain(&failure);
        }
    }

    // The row is made before the lock is taken, so that one line being read does not hold up
    // every other thread that is logging.
    fn wait_to_keep(&self, line: &str) -> Result<(), String> {
        let row = self.row_of(line);
        let mut waiting = self.waiting();
        if waiting.rows.len() >= MOST_WAITING {
            // Said once for the lines let go, not for each, which would be a flood on top of the
            // one that caused it.
            if waiting.said_letting_go {
                return Ok(());
            }
            waiting.said_letting_go = true;
            return Err("too many lines were waiting".to_owned());
        }
        let Some(row) = row? else {
            return Ok(());
        };
        waiting.rows.push(row);
        // Kept in batches, a second after the first line waiting, so that a request that writes
        // five lines makes one trip to the database. Where nothing is running that could wait the
        // second, as when the server is stopping, the line is for `flush` to keep.
        if !waiting.timer_asleep
            && let Ok(runtime) = Handle::try_current()
        {
            waiting.timer_asleep = true;
            // Let go of before the timer is spawned: a runtime that is shutting down drops what it
            // is given at once, on this thread, and `Woken` would then take the lock this still
            // held, and wait on itself.
            drop(waiting);
            let woken = Woken(self.clone());
            runtime.spawn(async move {
                tokio::time::sleep(A_SECOND).await;
                let stream = woken.0.clone();
                drop(woken);
                stream.keep_what_is_waiting().await;
            });
        }
        Ok(())
    }

    /// Keeps every line waiting, and removes the entries that are old if it is time to. Never
    /// fails: a failure is said on standard error and the lines are let go, rather than kept in
    /// memory against a database that may stay away.
    ///
    /// A timer still asleep is left to wake: it then finds nothing waiting, or what was written
    /// since, and keeps it.
    pub async fn flush(&self) {
        self.keep_what_is_waiting().await;
    }

    async fn keep_what_is_waiting(&self) {
        let mut last_removed = self.inner.keeping.lock().await;
        let rows = {
            let mut waiting = self.waiting();
            waiting.said_letting_go = false;
            std::mem::take(&mut waiting.rows)
        };
        if rows.is_empty() {
            return;
        }
        if let Err(failure) = self.inner.options.table.keep(&rows).await {
            self.complain(&failure.to_string());
            return;
        }
        // On its own, so that lines that were kept are not said to have failed, and so that
        // removing is tried again the next time lines are kept.
        if let Err(failure) = self.remove_what_is_old(&mut last_removed).await {
            self.complain(&failure.to_string());
        }
    }

    // Done as lines are kept, at most once an hour, so that nothing has to run only to do it, and
    // a server that writes nothing has nothing to remove.
    async fn remove_what_is_old(&self, last_removed: &mut Option<i64>) -> Result<(), Failure> {
        let now = (self.inner.options.now)().to_millis();
        if last_removed.is_some_and(|last| now - last < AN_HOUR) {
            return Ok(());
        }
        self.inner
            .options
            .table
            .remove_before(ReadOnlyDate::from_millis(now - SEVEN_DAYS)?)
            .await?;
        // Only once it worked, so that a removal that failed is not put off for an hour while the
        // table grows.
        *last_removed = Some(now);
        Ok(())
    }

    // The row a line is kept as, or none for a line less severe than the stream is asked to keep.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::float_cmp,
        reason = "a level is cast and compared back exactly to find whether it is a small whole \
                  number, and a moment is cut to its millisecond once it is known to be in range"
    )]
    fn row_of(&self, line: &str) -> Result<Option<LogRow>, String> {
        let text = line
            .strip_suffix('\n')
            .map_or(line, |text| text.strip_suffix('\r').unwrap_or(text));
        let parsed = match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(fields)) => Some(fields),
            _ => None,
        };
        let Some(fields) = parsed else {
            // Not a line of the logger's, such as a stack trace written by something else. It says
            // nothing of how severe it is, so it is read as information, and kept whatever the
            // stream is asked to keep: it is more likely a failure than chatter.
            let mut whole = Map::new();
            whole.insert("line".to_owned(), Value::String(without_secrets(text)));
            return Ok(Some(LogRow {
                written_at: (self.inner.options.now)(),
                level: level_of(Severity::Info),
                message: without_secrets(text),
                details: Value::Object(whole).to_string(),
            }));
        };
        let level = match fields.get("level").and_then(Value::as_f64) {
            None => level_of(Severity::Info),
            Some(said) => {
                if self
                    .inner
                    .options
                    .keep_from
                    .is_some_and(|keep_from| said < f64::from(level_of(keep_from)))
                {
                    return Ok(None);
                }
                // The table holds a small whole number. A level that is none would be refused by
                // the database with every other line of its batch, so the line is let go here.
                let whole = said as i16;
                if f64::from(whole) != said {
                    return Err(format!("a line's level was {said}"));
                }
                whole
            }
        };
        let written_at = fields
            .get("time")
            .and_then(Value::as_f64)
            .filter(|time| time.abs() <= LAST_MILLISECOND)
            .and_then(|time| ReadOnlyDate::from_millis(time.trunc() as i64).ok())
            .unwrap_or_else(|| (self.inner.options.now)());
        let message = fields.get("msg").and_then(Value::as_str).unwrap_or("");
        Ok(Some(LogRow {
            written_at,
            level,
            message: without_secrets(message),
            details: cleaned(&Value::Object(fields.clone())).to_string(),
        }))
    }

    fn complain(&self, failure: &str) {
        let said = format!("The server's log could not be kept in the database: {failure}\n");
        match &self.inner.options.complain {
            Some(complain) => complain(&said),
            None => eprint!("{said}"),
        }
    }
}
