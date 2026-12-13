//! The world of the server log's own feature, and its steps: the log kept in Postgres on a database
//! of the scenario's own, written by the logger through the stream that copies it there, and read
//! back through the adapter, in a transaction of its own as every reading is. What the application
//! does with what is read is for the features of the operations to say. Included by the steps of
//! the feature.
//!
//! The file the logger writes to is a list of lines kept in memory, and standard error a list of
//! what was said, so that a scenario can see both. The database is the scenario's own, behind a
//! table that can be told to fail.
use std::fmt;
use std::panic::AssertUnwindSafe;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::server_log::{LogEntry, LogFilter, ServerLog, Severity};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::log_lines::LogLines;
use croquetscores_infrastructure::postgres_server_log::{PostgresServerLog, severity_of};
use croquetscores_infrastructure::server_log_stream::{
    Clock, LogFile, LogRow, LogTable, PostgresLogTable, ServerLogStream, ServerLogStreamOptions,
};
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use futures::FutureExt;
use serde_json::Value;
use sqlx::Row;
use tracing_subscriber::layer::SubscriberExt;

use crate::database::ScenarioDatabase;
use crate::server_log_rows::{keep_line, messages_kept};

/// A list of what was handed to it, shared with whatever hands it over.
#[derive(Debug, Default, Clone)]
struct Said(Arc<Mutex<Vec<String>>>);

impl Said {
    /// Adds `text` to the list.
    ///
    /// # Panics
    ///
    /// Where a lock on the list has been poisoned by a panic while it was held.
    fn push(&self, text: &str) {
        self.0.lock().expect("the list").push(text.to_owned());
    }

    /// Everything on the list, in order.
    ///
    /// # Panics
    ///
    /// Where a lock on the list has been poisoned by a panic while it was held.
    fn all(&self) -> Vec<String> {
        self.0.lock().expect("the list").clone()
    }
}

impl LogFile for Said {
    /// Writes `line` to the file, which here is the list.
    ///
    /// # Panics
    ///
    /// Where a lock on the list has been poisoned by a panic while it was held.
    fn write(&self, line: &str) {
        self.push(line);
    }
}

/// The table in the scenario's database, failing where the scenario says it does.
struct FailingTable {
    table: PostgresLogTable,
    failing: Arc<AtomicBool>,
    failing_removal: Arc<AtomicBool>,
}

#[async_trait]
impl LogTable for FailingTable {
    async fn keep(&self, rows: &[LogRow]) -> Result<(), Failure> {
        if self.failing.load(Ordering::SeqCst) {
            return Err("The database is away.".into());
        }
        self.table.keep(rows).await
    }

    async fn remove_before(&self, moment: ReadOnlyDate) -> Result<(), Failure> {
        if self.failing.load(Ordering::SeqCst) || self.failing_removal.load(Ordering::SeqCst) {
            return Err("The database is away.".into());
        }
        self.table.remove_before(moment).await
    }
}

/// The logger and the stream it writes to.
struct Writing {
    stream: ServerLogStream,
    file: Said,
    said: Said,
}

impl fmt::Debug for Writing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Writing")
    }
}

#[derive(Debug, Default, World)]
pub struct ServerLogs {
    /// The database the log is kept in, dropped once the scenario is over.
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    log: Option<Arc<PostgresServerLog>>,
    /// What the last reading answered.
    read: Option<Vec<LogEntry>>,
    /// How many entries the last removal answered it removed.
    removed: Option<u64>,
    /// The moment the scenario says it is, which the logger and the stream read as it changes.
    now: Arc<Mutex<Option<ReadOnlyDate>>>,
    writing: Option<Writing>,
    /// The least severe line the logger is told to write. Everything, unless the scenario says.
    logger_from: Option<Severity>,
    failing: Arc<AtomicBool>,
    failing_removal: Arc<AtomicBool>,
    /// What writing or flushing raised, if anything did.
    raised: Option<String>,
}

/// The features write a moment as the old site's tests do, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment, which is a fault in the scenario.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}

impl ServerLogs {
    /// The scenario's database.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("There is no database.")
    }

    /// Reads as a request would, in a transaction of its own.
    ///
    /// # Panics
    ///
    /// Where there is no log yet, or the reading fails.
    async fn read_with(&mut self, filter: LogFilter) {
        let log = Arc::clone(self.log.as_ref().expect("There is no log."));
        let read = self
            .unit_of_work
            .as_ref()
            .expect("There is no log.")
            .in_read_only_transaction(|| async move { log.read(&filter).await })
            .await
            .expect("the entries");
        self.read = Some(read);
    }

    /// The entries the last reading answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet.
    fn entries(&self) -> &[LogEntry] {
        self.read.as_deref().expect("Nothing has been read.")
    }

    /// The logger and the stream it writes to.
    ///
    /// # Panics
    ///
    /// Where there is no server log kept in the database yet.
    fn writing(&self) -> &Writing {
        self.writing
            .as_ref()
            .expect("There is no server log kept in the database.")
    }

    /// A clock that reads the moment the scenario says it is.
    ///
    /// # Panics
    ///
    /// Never itself. The clock it answers panics when it is read where no moment has been named, or
    /// where the lock on the moment has been poisoned by a panic while it was held.
    fn clock(&self) -> Clock {
        let now = Arc::clone(&self.now);
        Arc::new(move || {
            now.lock()
                .expect("the moment")
                .expect("No moment has been named.")
        })
    }

    /// A stream over the scenario's database, keeping from `keep_from` where it is said.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn stream_from(&mut self, keep_from: Option<Severity>) {
        let file = Said::default();
        let said = Said::default();
        let complaints = said.clone();
        let stream = ServerLogStream::new(ServerLogStreamOptions {
            file: Arc::new(file.clone()),
            table: Arc::new(FailingTable {
                table: PostgresLogTable::new(self.database().pool()),
                failing: Arc::clone(&self.failing),
                failing_removal: Arc::clone(&self.failing_removal),
            }),
            now: self.clock(),
            keep_from,
            complain: Some(Arc::new(move |text: &str| complaints.push(text))),
        });
        self.writing = Some(Writing { stream, file, said });
    }

    /// Logs through the logger, as the server does, told what to write from as the scenario says,
    /// with each line it writes handed to the stream. A panic is what raising is in Rust, and is
    /// kept to be asked about rather than ending the scenario.
    ///
    /// # Panics
    ///
    /// Where there is no server log kept in the database yet. A panic while logging is kept, and is
    /// not this one.
    fn log(&mut self, logging: impl FnOnce()) {
        let stream = self.writing().stream.clone();
        let lines = LogLines::new(
            self.logger_from.unwrap_or(Severity::Trace),
            self.clock(),
            Arc::new(move |line: &str| stream.write(line)),
        );
        let subscriber = tracing_subscriber::registry().with(lines);
        let ran = std::panic::catch_unwind(AssertUnwindSafe(|| {
            tracing::subscriber::with_default(subscriber, logging);
        }));
        if let Err(raised) = ran {
            self.raised = Some(format!("{raised:?}"));
        }
    }

    /// The entry kept last.
    ///
    /// # Panics
    ///
    /// Where there is no database yet, it cannot be reached or does not answer, or nothing was
    /// kept.
    async fn newest(&self) -> (i64, i16, String, Value) {
        let row = sqlx::query(
            "select floor(extract(epoch from written_at) * 1000)::bigint as written_ms, severity,
                    message, details
               from server_log order by kept desc limit 1",
        )
        .fetch_optional(&mut self.database().connect().await)
        .await
        .expect("the newest entry")
        .expect("Nothing was kept.");
        (
            row.get("written_ms"),
            row.get("severity"),
            row.get("message"),
            row.get("details"),
        )
    }
}

/// The severity called `written`.
///
/// # Panics
///
/// Where there is no severity called `written`, which is a fault in the scenario.
fn severity(written: &str) -> Severity {
    written
        .parse::<Severity>()
        .unwrap_or_else(|_| panic!("There is no severity called {written}."))
}

/// Made once for the scenario, with the stream over it keeping every line. Said again with a
/// severity, the stream is made again to keep from it, over the same database.
///
/// # Panics
///
/// Where `from` names no severity, as `severity` says, or where the scenario's database cannot be
/// made, as `ScenarioDatabase::create` says.
#[given(regex = r"^a server log kept in the database(?: from the severity (\w+))?$")]
async fn a_server_log(world: &mut ServerLogs, from: String) {
    if world.database.is_none() {
        let database = ScenarioDatabase::create().await;
        let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
        world.log = Some(Arc::new(PostgresServerLog::new(Arc::clone(&unit_of_work))));
        world.unit_of_work = Some(unit_of_work);
        world.database = Some(database);
    }
    world.stream_from((!from.is_empty()).then(|| severity(&from)));
}

/// Says it is the moment `written`, for the logger and the stream alike.
///
/// # Panics
///
/// Where `written` is not a moment, as `moment` says, or where a lock on the moment has been
/// poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut ServerLogs, written: String) {
    *world.now.lock().expect("the moment") = Some(moment(&written));
}

/// Tells the logger to write nothing less severe than `from`.
///
/// # Panics
///
/// Where `from` names no severity, as `severity` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^a logger told to write from the severity (\w+)$")]
fn a_logger_told_to_write_from(world: &mut ServerLogs, from: String) {
    world.logger_from = Some(severity(&from));
}

#[given(expr = "the database cannot be written to")]
fn the_database_cannot_be_written_to(world: &mut ServerLogs) {
    world.failing.store(true, Ordering::SeqCst);
}

#[given(expr = "the database cannot remove entries")]
fn the_database_cannot_remove_entries(world: &mut ServerLogs) {
    world.failing_removal.store(true, Ordering::SeqCst);
}

#[given(expr = "the database can be written to again")]
fn the_database_can_be_written_to_again(world: &mut ServerLogs) {
    world.failing.store(false, Ordering::SeqCst);
    world.failing_removal.store(false, Ordering::SeqCst);
}

// Logging -----------------------------------------------------------------------

// `tracing` names a line's level where it is written, so the severity a scenario says is chosen
// among them here. It has no Fatal, and the logger writes none.
macro_rules! logged {
    ($severity:expr, $($line:tt)+) => {
        match $severity {
            Severity::Trace => tracing::trace!($($line)+),
            Severity::Debug => tracing::debug!($($line)+),
            Severity::Info => tracing::info!($($line)+),
            Severity::Warn => tracing::warn!($($line)+),
            Severity::Error => tracing::error!($($line)+),
            Severity::Fatal => panic!("The logger writes nothing at the severity Fatal."),
        }
    };
}

// A step of either keyword is the same step, so "the server logs" and "the log is flushed" are
// defined once and read as a Given or a When alike.
/// Logs `message` at the severity `written`, carrying `reference` where the step names one.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no server log kept in
/// the database yet, as `ServerLogs::writing` says. A panic while logging is kept to be asked
/// about, and is not this step's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the server logs "([^"]*)" at the severity (\w+)(?: with the reference "([^"]*)")?$"#
)]
#[when(
    regex = r#"^the server logs "([^"]*)" at the severity (\w+)(?: with the reference "([^"]*)")?$"#
)]
fn the_server_logs(world: &mut ServerLogs, message: String, written: String, reference: String) {
    let at = severity(&written);
    if reference.is_empty() {
        world.log(|| logged!(at, "{message}"));
    } else {
        world.log(|| logged!(at, correlationId = reference.as_str(), "{message}"));
    }
}

/// A reference with a null character in it, which Postgres will not keep in text.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no server log kept in
/// the database yet, as `ServerLogs::writing` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the server logs "([^"]*)" at the severity (\w+) with a null character in its reference$"#
)]
fn the_server_logs_a_null_character(world: &mut ServerLogs, message: String, written: String) {
    let at = severity(&written);
    world.log(|| logged!(at, correlationId = "a\u{0}b", "{message}"));
}

/// Logs `message` at the severity `written`, for a request to `address`.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no server log kept in
/// the database yet, as `ServerLogs::writing` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the server logs "([^"]*)" at the severity (\w+) for the address "([^"]*)"$"#)]
fn the_server_logs_for_an_address(
    world: &mut ServerLogs,
    message: String,
    written: String,
    address: String,
) {
    let at = severity(&written);
    world.log(|| {
        logged!(
            at,
            req.method = "GET",
            req.url = address.as_str(),
            "{message}"
        );
    });
}

// Logged from a thread of its own, which has no timer to keep what is waiting a second after the
// first line: the lines are then all waiting when the scenario asks what was let go, however long
// logging so many takes, as they are when one request writes them in the TypeScript site.
/// Logs `count` lines at the severity `written`, from a thread of its own.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no server log kept in
/// the database yet, as `ServerLogs::writing` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^the server logs (\d+) lines at the severity (\w+)$")]
fn the_server_logs_so_many_lines(world: &mut ServerLogs, count: usize, written: String) {
    let at = severity(&written);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            world.log(|| {
                for each in 0..count {
                    logged!(at, "Line {each}");
                }
            });
        });
    });
}

/// Written by something other than the logger, as a stack trace is.
///
/// # Panics
///
/// Where there is no server log kept in the database yet, as `ServerLogs::writing` says. A panic
/// while writing is kept to be asked about, and is not this step's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the server writes {string} to its log")]
fn the_server_writes(world: &mut ServerLogs, text: String) {
    let stream = world.writing().stream.clone();
    let ran = std::panic::catch_unwind(AssertUnwindSafe(|| stream.write(&format!("{text}\n"))));
    if let Err(raised) = ran {
        world.raised = Some(format!("{raised:?}"));
    }
}

/// Flushes the stream, keeping what it raises.
///
/// # Panics
///
/// Where there is no server log kept in the database yet, as `ServerLogs::writing` says. A panic
/// while flushing is kept to be asked about, and is not this step's.
#[given(expr = "the log is flushed")]
#[when(expr = "the log is flushed")]
async fn the_log_is_flushed(world: &mut ServerLogs) {
    let stream = world.writing().stream.clone();
    if let Err(raised) = AssertUnwindSafe(stream.flush()).catch_unwind().await {
        world.raised = Some(format!("{raised:?}"));
    }
}

// Longer than the second the stream waits before keeping what is waiting, so that it has.
#[when(expr = "two seconds pass")]
async fn two_seconds_pass(_world: &mut ServerLogs) {
    tokio::time::sleep(Duration::from_secs(2)).await;
}

// What was kept --------------------------------------------------------------------

/// Checks `count` entries are kept.
///
/// # Panics
///
/// Where there is no database yet, it cannot be read, or another number of entries is kept.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) kept$")]
async fn so_many_kept(world: &mut ServerLogs, count: usize) {
    assert_eq!(messages_kept(world.database()).await.len(), count);
}

/// Checks the newest entry says `said`.
///
/// # Panics
///
/// Where nothing was kept, the database cannot be read, as `ServerLogs::newest` says, or the newest
/// entry says something else.
#[then(expr = "the newest entry says {string}")]
async fn the_newest_entry_says(world: &mut ServerLogs, said: String) {
    assert_eq!(world.newest().await.2, said);
}

// The number the entry was kept with is read back as a severity by the adapter's own reading of
// it, which the reading's scenarios hold.
/// Checks the newest entry has the severity `written`.
///
/// # Panics
///
/// Where `written` names no severity, nothing was kept, the database cannot be read, as
/// `ServerLogs::newest` says, or the newest entry has another severity.
#[then(regex = r"^the newest entry has the severity (\w+)$")]
async fn the_newest_entry_has_the_severity(world: &mut ServerLogs, written: String) {
    assert_eq!(severity_of(world.newest().await.1), severity(&written));
}

/// Checks the newest entry was written at `written`.
///
/// # Panics
///
/// Where `written` is not a moment, nothing was kept, the database cannot be read, as
/// `ServerLogs::newest` says, or the newest entry was written at another moment.
#[then(expr = "the newest entry was written at {string}")]
async fn the_newest_entry_was_written_at(world: &mut ServerLogs, written: String) {
    assert_eq!(world.newest().await.0, moment(&written).to_millis());
}

/// Checks the newest entry carries the reference `reference`.
///
/// # Panics
///
/// Where nothing was kept, the database cannot be read, as `ServerLogs::newest` says, or the newest
/// entry carries no reference or another one.
#[then(expr = "the newest entry carries the reference {string}")]
async fn the_newest_entry_carries_the_reference(world: &mut ServerLogs, reference: String) {
    assert_eq!(
        world.newest().await.3.get("correlationId"),
        Some(&Value::String(reference))
    );
}

/// Checks the newest entry is of a request to `address`.
///
/// # Panics
///
/// Where nothing was kept, the database cannot be read, as `ServerLogs::newest` says, or the newest
/// entry has no address or another one.
#[then(expr = "the newest entry's address is {string}")]
async fn the_newest_entrys_address_is(world: &mut ServerLogs, address: String) {
    assert_eq!(
        world.newest().await.3.pointer("/req/url"),
        Some(&Value::String(address))
    );
}

// The file and the failures --------------------------------------------------------

/// Checks the file received the one line it was written, ending as it was written.
///
/// # Panics
///
/// Where there is no server log kept in the database yet, the file received other than one line, or
/// the line lost its ending or is not the one written.
#[then(expr = "the file has received the line as it was written")]
fn the_file_has_received_the_line(world: &mut ServerLogs) {
    let file = world.writing().file.all();
    assert_eq!(file.len(), 1, "The file has received {file:?}.");
    let line = &file[0];
    assert!(line.ends_with('\n'), "The line lost its ending.");
    assert!(line.contains("Server listening"), "The line is {line}.");
}

/// Checks the file received nothing.
///
/// # Panics
///
/// Where there is no server log kept in the database yet, or the file received something.
#[then(expr = "the file has received nothing")]
fn the_file_has_received_nothing(world: &mut ServerLogs) {
    let file = world.writing().file.all();
    assert!(file.is_empty(), "The file has received {file:?}.");
}

/// Checks nothing writing or flushing did raised an error.
///
/// # Panics
///
/// Where something did.
#[then(expr = "no error was raised")]
fn no_error_was_raised(world: &mut ServerLogs) {
    assert_eq!(world.raised, None);
}

/// Checks standard error said once that the log could not be kept.
///
/// # Panics
///
/// Where there is no server log kept in the database yet, or standard error said something else, or
/// more or less than once.
#[then(expr = "standard error says the log could not be kept")]
fn standard_error_says(world: &mut ServerLogs) {
    let said = world.writing().said.all();
    assert_eq!(said.len(), 1, "Standard error says {said:?}.");
    assert!(said[0].contains("could not be kept"), "{}", said[0]);
}

/// An entry, as the logger's stream wrote it: when, what it said, how severe it was where the
/// scenario says, and the reference a reader was shown where it carried one. A part the step does
/// not say is an empty capture.
///
/// # Panics
///
/// Where there is no database yet, `written_at` is not a moment, `severity` names no level, or the
/// database does not keep the entry, as `keep_line` says.
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "([^"]*)"(?: at the severity (\w+))?(?: with the reference "([^"]*)")?$"#
)]
async fn an_entry(
    world: &mut ServerLogs,
    written_at: String,
    message: String,
    severity: String,
    reference: String,
) {
    let severity = Some(severity.as_str()).filter(|written| !written.is_empty());
    let reference = Some(reference.as_str()).filter(|written| !written.is_empty());
    keep_line(
        world.database(),
        moment(&written_at),
        &message,
        severity,
        reference,
    )
    .await;
}

/// Keeps `count` entries written at `written_at`.
///
/// # Panics
///
/// Where there is no database yet, `written_at` is not a moment, or the database does not keep the
/// entries, as `keep_line` says.
#[given(regex = r#"^(\d+) entries written at "([^"]*)"$"#)]
async fn entries_written(world: &mut ServerLogs, count: usize, written_at: String) {
    for each in 0..count {
        keep_line(
            world.database(),
            moment(&written_at),
            &format!("Entry {each}"),
            None,
            None,
        )
        .await;
    }
}

/// What none of the steps below says is not asked for: no severity, no text, and as many as the
/// feature's own reading asks, which is more than any scenario keeps unless it says "at most".
const MANY: u32 = 1000;

/// Reads the entries, from the severity `from` where the step names one.
///
/// # Panics
///
/// Where `from` names no severity, there is no log yet, or the reading fails, as
/// `ServerLogs::read_with` says.
#[when(regex = r"^the entries are read(?: from the severity (\w+))?$")]
async fn read(world: &mut ServerLogs, from: String) {
    world
        .read_with(LogFilter {
            severity: (!from.is_empty()).then(|| severity(&from)),
            mentioning: None,
            limit: MANY,
        })
        .await;
}

/// Reads at most `limit` entries.
///
/// # Panics
///
/// Where there is no log yet, or the reading fails, as `ServerLogs::read_with` says.
#[when(regex = r"^at most (\d+) entries are read$")]
async fn read_at_most(world: &mut ServerLogs, limit: u32) {
    world
        .read_with(LogFilter {
            severity: None,
            mentioning: None,
            limit,
        })
        .await;
}

/// Reads the entries mentioning `text`, from the severity `from` where the step names one.
///
/// # Panics
///
/// Where `from` names no severity, there is no log yet, or the reading fails, as
/// `ServerLogs::read_with` says.
#[when(regex = r#"^the entries are looked up for "([^"]*)"(?: from the severity (\w+))?$"#)]
async fn looked_up(world: &mut ServerLogs, text: String, from: String) {
    world
        .read_with(LogFilter {
            severity: (!from.is_empty()).then(|| severity(&from)),
            mentioning: Some(text),
            limit: MANY,
        })
        .await;
}

/// Checks the first entry read says `said`.
///
/// # Panics
///
/// Where nothing has been read, no entry was read, or the first says something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry read says {string}")]
fn first_says(world: &mut ServerLogs, said: String) {
    assert_eq!(
        world.entries().first().map(|entry| entry.message.as_str()),
        Some(said.as_str())
    );
}

/// Checks `count` entries were read.
///
/// # Panics
///
/// Where nothing has been read, or another number of entries was read.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) read$")]
fn so_many_read(world: &mut ServerLogs, count: usize) {
    assert_eq!(world.entries().len(), count);
}

/// Checks the first entry read has the severity `written`.
///
/// # Panics
///
/// Where `written` names no severity, nothing has been read, no entry was read, or the first has
/// another severity.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the first entry read has the severity (\w+)$")]
fn first_has_the_severity(world: &mut ServerLogs, written: String) {
    assert_eq!(
        world.entries().first().map(|entry| entry.severity),
        Some(severity(&written))
    );
}

/// Checks no entry was read.
///
/// # Panics
///
/// Where nothing has been read, or an entry was read.
#[then(expr = "no entry is read")]
fn none_read(world: &mut ServerLogs) {
    assert!(world.entries().is_empty(), "Entries were read.");
}

/// Removed as a request would, in a transaction of its own.
///
/// # Panics
///
/// Where there is no log yet, `moment_written` is not a moment, or the removal fails.
#[when(regex = r#"^the entries older than "([^"]*)" are removed$"#)]
async fn remove_older(world: &mut ServerLogs, moment_written: String) {
    let log = Arc::clone(world.log.as_ref().expect("There is no log."));
    let at = moment(&moment_written);
    let removed = world
        .unit_of_work
        .as_ref()
        .expect("There is no log.")
        .in_transaction(|| async move { log.remove_before(at).await })
        .await
        .expect("the removal");
    world.removed = Some(removed);
}

/// Checks an entry kept says `said`.
///
/// # Panics
///
/// Where there is no database yet, it cannot be read, or no entry says it.
#[then(expr = "an entry says {string}")]
async fn an_entry_says(world: &mut ServerLogs, said: String) {
    assert!(
        messages_kept(world.database()).await.contains(&said),
        "No entry says it."
    );
}

/// Checks no entry kept says `said`.
///
/// # Panics
///
/// Where there is no database yet, it cannot be read, or an entry says it.
#[then(expr = "no entry says {string}")]
async fn no_entry_says(world: &mut ServerLogs, said: String) {
    assert!(
        !messages_kept(world.database()).await.contains(&said),
        "An entry says it."
    );
}

/// Checks the removal answered it removed `count` entries.
///
/// # Panics
///
/// Where nothing was removed yet, or the removal answered another number.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:was|were) removed$")]
fn so_many_removed(world: &mut ServerLogs, count: u64) {
    assert_eq!(world.removed, Some(count));
}
