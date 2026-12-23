//! The world of the server log's own feature, and its steps: a journal of the scenario's own
//! (`stand_in_journal.rs`), written to by the logger as the server writes to its standard output,
//! or given entries as the journal holds them, and read back through the adapter. What the
//! application does with what is read is for the features of the operations to say. Included by
//! the steps of the feature.
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::logs::server_log::{
    LogEntry, LogFilter, ServerLog, Severity, Starting,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::logs::journal_server_log::JournalServerLog;
use croquetscores_infrastructure::logs::log_lines::LogLines;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};
use tracing_subscriber::layer::SubscriberExt;

use crate::stand_in_journal::{StandInJournal, site_line};

/// What journald takes as one line, its `LineMax` as it is by default, past which it splits a line
/// into parts.
const LINE_MAX: usize = 48 * 1024;

/// What the scenario says the journal's program is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Program {
    /// The stand-in, answering the journal's file.
    #[default]
    StandIn,
    /// A program that is not there to be run.
    Missing,
}

#[derive(Debug, Default, World)]
pub struct ServerLogs {
    journal: Option<StandInJournal>,
    program: Program,
    /// What the last reading answered.
    read: Option<Result<Vec<LogEntry>, String>>,
    /// The moment the scenario says it is, which the logger writes its lines at and the journal
    /// takes them at.
    now: Arc<Mutex<Option<ReadOnlyDate>>>,
    /// The least severe line the logger is told to write. Everything, unless the scenario says.
    logger_from: Option<Severity>,
}

/// The features write a moment without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment, which is a fault in the scenario.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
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

/// Where a step captured nothing, nothing.
fn said(captured: &str) -> Option<&str> {
    (!captured.is_empty()).then_some(captured)
}

/// `written` with each `\u` and four hexadecimal digits in it read as the character they name, as
/// a feature writes a character that cannot be seen. Anything else is as it is written.
fn unescaped(written: &str) -> String {
    let mut text = String::with_capacity(written.len());
    let mut rest = written;
    while let Some(at) = rest.find("\\u") {
        let named = rest
            .get(at + 2..at + 6)
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .and_then(char::from_u32);
        text.push_str(&rest[..at]);
        if let Some(character) = named {
            text.push(character);
            rest = &rest[at + 6..];
        } else {
            text.push_str("\\u");
            rest = &rest[at + 2..];
        }
    }
    text.push_str(rest);
    text
}

impl ServerLogs {
    /// The scenario's journal.
    ///
    /// # Panics
    ///
    /// Where there is none yet.
    fn journal(&self) -> &StandInJournal {
        self.journal
            .as_ref()
            .expect("There is no journal of the site's.")
    }

    /// The moment the scenario says it is, or the machine's where it says none.
    ///
    /// # Panics
    ///
    /// Where the lock on the moment has been poisoned by a panic while it was held.
    fn now(&self) -> ReadOnlyDate {
        self.now.lock().expect("the moment").unwrap_or_else(|| {
            ReadOnlyDate::from_millis(
                i64::try_from(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .expect("a moment after 1970")
                        .as_millis(),
                )
                .expect("a moment in range"),
            )
            .expect("a moment the site can hold")
        })
    }

    /// Logs through the logger, as the server does, told what to write from as the scenario says,
    /// with each line it writes taken by the journal at the moment the scenario says it is.
    ///
    /// # Panics
    ///
    /// Where there is no journal yet.
    fn log(&self, logging: impl FnOnce()) {
        let written = Arc::new(Mutex::new(Vec::<String>::new()));
        let kept = Arc::clone(&written);
        let now = self.now();
        let lines = LogLines::new(
            self.logger_from.unwrap_or(Severity::Trace),
            Arc::new(move || now),
            Arc::new(move |line: &str| {
                kept.lock()
                    .expect("the lines")
                    .push(line.trim_end_matches(['\n', '\r']).to_owned());
            }),
        );
        let subscriber = tracing_subscriber::registry().with(lines);
        tracing::subscriber::with_default(subscriber, logging);
        let journal = self.journal();
        let entries: Vec<Value> = written
            .lock()
            .expect("the lines")
            .iter()
            .map(|line| journal.entry(line, now, None))
            .collect();
        journal.hold(&entries);
    }

    /// Reads as the page and the summary read, through the adapter.
    ///
    /// # Panics
    ///
    /// Where there is no journal yet.
    async fn read_with(&mut self, filter: LogFilter) {
        let program = match self.program {
            Program::StandIn => self.journal().program().to_path_buf(),
            Program::Missing => self
                .journal()
                .program()
                .with_file_name("no-such-program-as-this"),
        };
        let read: Result<Vec<LogEntry>, Failure> =
            JournalServerLog::new(program).read(&filter).await;
        self.read = Some(read.map_err(|failure| failure.to_string()));
    }

    /// The entries the last reading answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading failed.
    fn entries(&self) -> &[LogEntry] {
        match self.read.as_ref().expect("Nothing has been read.") {
            Ok(entries) => entries,
            Err(failure) => panic!("The reading failed: {failure}"),
        }
    }

    /// The first entry the last reading answered.
    ///
    /// # Panics
    ///
    /// Where nothing was read, as `entries` says, or no entry was.
    fn first(&self) -> &LogEntry {
        self.entries().first().expect("No entry was read.")
    }
}

/// A filter of the scenario's: from the severity `from` where it names one, mentioning `text`
/// where it names some, and no more than `limit`.
///
/// # Panics
///
/// Where `from` names no severity, as `severity` says.
fn filter(from: &str, text: Option<String>, limit: u32) -> LogFilter {
    LogFilter {
        severity: said(from).map(severity),
        mentioning: text,
        since: None,
        until: None,
        starting: Starting::AtTheNewest,
        limit,
    }
}

/// As many as any scenario holds, so that a reading not limited by its scenario is not limited.
const EVERY: u32 = 100_000;

// The journal -----------------------------------------------------------------------

#[given(expr = "the site's journal")]
fn the_sites_journal(world: &mut ServerLogs) {
    world.journal = Some(StandInJournal::create());
}

/// Sets the moment the logger writes at and the journal takes lines at.
///
/// # Panics
///
/// Where `written` is not a moment, as `moment` says, or the lock on the moment has been poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut ServerLogs, written: String) {
    *world.now.lock().expect("the moment") = Some(moment(&written));
}

/// # Panics
///
/// Where `written` names no severity, as `severity` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^a logger told to write from the severity (\w+)$")]
fn a_logger_told_to_write_from(world: &mut ServerLogs, written: String) {
    world.logger_from = Some(severity(&written));
}

#[given(expr = "a journal that cannot be run")]
fn a_journal_that_cannot_be_run(world: &mut ServerLogs) {
    world.program = Program::Missing;
}

/// # Panics
///
/// Where there is no journal yet, or its file cannot be taken away.
#[given(expr = "a journal that ends in failure")]
fn a_journal_that_ends_in_failure(world: &mut ServerLogs) {
    world.journal().take_away();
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

/// Logs `message` at the severity `written`, carrying `reference` where the step names one.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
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

/// Logs `message` at the severity `written`, carrying `details` as the site carries what a failure
/// carried: as text, under `details` (`errors.rs`).
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the server logs "([^"]*)" at the severity (\w+) with the details "(.*)"$"#)]
fn the_server_logs_with_details(
    world: &mut ServerLogs,
    message: String,
    written: String,
    details: String,
) {
    let at = severity(&written);
    world.log(|| logged!(at, details = %details, "{message}"));
}

/// Logs `message` at the severity `written`, for a request to `address`.
///
/// # Panics
///
/// Where `written` names no severity, as `severity` says, or where there is no journal yet.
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

// Entries the journal holds -------------------------------------------------------------

/// An entry of the site's, written at `written_at`, saying `message` at the severity `written`
/// (Info, where it names none), with the reference, the journal's name for it, the moment the
/// journal took it (when it was written, where it names none), and held as bytes, each where the
/// step says. What it says may hold quotation marks, and `\u` and four digits for a character that
/// cannot be seen.
///
/// # Panics
///
/// Where a moment is not one, or `written` names no severity, or there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "cucumber hands a step what it captured by value, a capture to an argument"
)]
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "(.*?)"(?: at the severity (\w+))?(?: with the reference "([^"]*)")?(?: that the journal names "([^"]*)")?(?: that the journal took at "([^"]*)")?( that the journal holds as bytes)?$"#
)]
fn an_entry_written_at(
    world: &mut ServerLogs,
    written_at: String,
    message: String,
    written: String,
    reference: String,
    cursor: String,
    taken_at: String,
    as_bytes: String,
) {
    let written_at = moment(&written_at);
    let line = site_line(
        Some(written_at),
        &unescaped(&message),
        said(&written),
        said(&reference),
    );
    let taken_at = said(&taken_at).map_or(written_at, moment);
    let journal = world.journal();
    let entry = if as_bytes.is_empty() {
        journal.entry(&line, taken_at, said(&cursor))
    } else {
        journal.entry_holding(&json!(line.as_bytes()), taken_at, said(&cursor))
    };
    journal.hold(&[entry]);
}

/// A line of the site's that says nothing of when it was written.
///
/// # Panics
///
/// Where the moment is not one, or there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^an entry with no moment saying "([^"]*)" that the journal took at "([^"]*)"$"#)]
fn an_entry_with_no_moment(world: &mut ServerLogs, message: String, taken_at: String) {
    let line = site_line(None, &message, None, None);
    let journal = world.journal();
    journal.hold(&[journal.entry(&line, moment(&taken_at), None)]);
}

/// `count` entries of the site's at Info, written at `written_at`, saying which they are.
///
/// # Panics
///
/// Where the moment is not one, or there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^(\d+) entries written at "([^"]*)"$"#)]
fn entries_written_at(world: &mut ServerLogs, count: usize, written_at: String) {
    let written_at = moment(&written_at);
    let journal = world.journal();
    let entries: Vec<Value> = (1..=count)
        .map(|each| {
            journal.entry(
                &site_line(Some(written_at), &format!("Entry {each}"), None, None),
                written_at,
                None,
            )
        })
        .collect();
    journal.hold(&entries);
}

/// What the journal holds that the site did not write as a line of its own, such as systemd's
/// lines about the service. The text may hold quotation marks.
///
/// # Panics
///
/// Where there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the journal holds "(.*)"$"#)]
fn the_journal_holds(world: &mut ServerLogs, text: String) {
    let now = world.now();
    let journal = world.journal();
    journal.hold(&[journal.entry(&text, now, None)]);
}

/// # Panics
///
/// Where there is no journal yet.
#[given(expr = "the journal holds bytes that are not text")]
fn the_journal_holds_bytes_that_are_not_text(world: &mut ServerLogs) {
    let now = world.now();
    let journal = world.journal();
    journal.hold(&[journal.entry_holding(&json!([0xff, 0xfe, b'{']), now, None)]);
}

/// A line of the site's of `length` characters, saying `message` and filled out after it, which
/// the journal took as parts of no more than `LINE_MAX` bytes each, as journald does.
///
/// # Panics
///
/// Where there is no journal yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^a line of (\d+) characters saying "([^"]*)" that the journal split$"#)]
fn a_line_the_journal_split(world: &mut ServerLogs, length: usize, message: String) {
    let now = world.now();
    let short = site_line(Some(now), &message, None, None);
    let filled = format!(
        "{message}{}",
        "x".repeat(length.saturating_sub(short.len()))
    );
    let line = site_line(Some(now), &filled, None, None);
    assert!(line.len() > LINE_MAX, "The line is too short to be split.");
    let journal = world.journal();
    let parts: Vec<Value> = line
        .as_bytes()
        .chunks(LINE_MAX)
        .map(|part| journal.entry(&String::from_utf8_lossy(part), now, None))
        .collect();
    journal.hold(&parts);
}

// Reading -----------------------------------------------------------------------

/// # Panics
///
/// Where `from` names no severity, as `severity` says, or there is no journal yet.
#[when(regex = r"^the entries are read(?: from the severity (\w+))?$")]
async fn the_entries_are_read(world: &mut ServerLogs, from: String) {
    world.read_with(filter(&from, None, EVERY)).await;
}

/// # Panics
///
/// Where `from` names no severity, as `severity` says, or there is no journal yet.
#[when(regex = r"^at most (\d+) entr(?:y|ies) (?:is|are) read(?: from the severity (\w+))?$")]
async fn at_most_entries_are_read(world: &mut ServerLogs, limit: u32, from: String) {
    world.read_with(filter(&from, None, limit)).await;
}

/// # Panics
///
/// Where the moment is not one, as `moment` says, or there is no journal yet.
#[when(expr = "the entries written since {string} are read")]
async fn the_entries_written_since_are_read(world: &mut ServerLogs, since: String) {
    world
        .read_with(LogFilter {
            severity: None,
            mentioning: None,
            since: Some(moment(&since)),
            until: None,
            starting: Starting::AtTheNewest,
            limit: EVERY,
        })
        .await;
}

/// # Panics
///
/// Where the moment is not one, as `moment` says, or there is no journal yet.
#[when(expr = "the entries written before {string} are read")]
async fn the_entries_written_before_are_read(world: &mut ServerLogs, until: String) {
    world
        .read_with(LogFilter {
            until: Some(moment(&until)),
            ..filter("", None, EVERY)
        })
        .await;
}

/// Reads the entries before the entry the journal names `named`, from the moment `since`.
///
/// # Panics
///
/// Where the moment is not one, as `moment` says, or there is no journal yet.
#[when(expr = "the entries before {string} written since {string} are read")]
async fn the_entries_before_since_are_read(world: &mut ServerLogs, named: String, since: String) {
    world
        .read_with(LogFilter {
            since: Some(moment(&since)),
            starting: Starting::Before(named),
            ..filter("", None, EVERY)
        })
        .await;
}

/// Reads the entries after the entry the journal names `named`, up to the moment `until`.
///
/// # Panics
///
/// Where the moment is not one, as `moment` says, or there is no journal yet.
#[when(expr = "the entries after {string} written before {string} are read")]
async fn the_entries_after_until_are_read(world: &mut ServerLogs, named: String, until: String) {
    world
        .read_with(LogFilter {
            until: Some(moment(&until)),
            starting: Starting::After(named),
            ..filter("", None, EVERY)
        })
        .await;
}

/// Reads the entries before the entry the journal names `named`.
///
/// # Panics
///
/// Where there is no journal yet.
#[when(expr = "the entries before {string} are read")]
async fn the_entries_before_are_read(world: &mut ServerLogs, named: String) {
    world
        .read_with(LogFilter {
            starting: Starting::Before(named),
            ..filter("", None, EVERY)
        })
        .await;
}

/// Reads no more than `limit` of the entries after the entry the journal names `named`, or every
/// one where the step names no limit.
///
/// # Panics
///
/// Where there is no journal yet.
#[when(
    regex = r#"^(?:at most (\d+) entr(?:y|ies) after|the entries after) "([^"]*)" (?:is|are) read$"#
)]
async fn the_entries_after_are_read(world: &mut ServerLogs, limit: String, named: String) {
    let limit = limit.parse().unwrap_or(EVERY);
    world
        .read_with(LogFilter {
            starting: Starting::After(named),
            ..filter("", None, limit)
        })
        .await;
}

/// Looks up `text`, which may hold quotation marks.
///
/// # Panics
///
/// Where `from` names no severity, as `severity` says, or there is no journal yet.
#[when(regex = r#"^the entries are looked up for "(.*?)"(?: from the severity (\w+))?$"#)]
async fn the_entries_are_looked_up(world: &mut ServerLogs, text: String, from: String) {
    world.read_with(filter(&from, Some(text), EVERY)).await;
}

// What was read -----------------------------------------------------------------------

/// # Panics
///
/// Where the first entry read does not say `message`, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the first entry read says "(.*)"$"#)]
fn the_first_entry_read_says(world: &mut ServerLogs, message: String) {
    assert_eq!(world.first().message, unescaped(&message));
}

/// # Panics
///
/// Where the first entry read is of another severity, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the first entry read has the severity (\w+)$")]
fn the_first_entry_read_has_the_severity(world: &mut ServerLogs, written: String) {
    assert_eq!(world.first().severity, severity(&written));
}

/// # Panics
///
/// Where the first entry read was written at another moment, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry read was written at {string}")]
fn the_first_entry_read_was_written_at(world: &mut ServerLogs, written: String) {
    assert_eq!(world.first().written_at, moment(&written));
}

/// # Panics
///
/// Where the first entry read carries another reference or none, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry read carries the reference {string}")]
fn the_first_entry_read_carries_the_reference(world: &mut ServerLogs, reference: String) {
    assert_eq!(
        world.first().details.get("correlationId"),
        Some(&json!(reference)),
        "{}",
        world.first().details
    );
}

/// # Panics
///
/// Where the first entry read has another id, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry read has the id {string}")]
fn the_first_entry_read_has_the_id(world: &mut ServerLogs, id: String) {
    assert_eq!(world.first().id, id);
}

/// # Panics
///
/// Where the first entry read was for another address or none, or none was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry read's address is {string}")]
fn the_first_entry_reads_address_is(world: &mut ServerLogs, address: String) {
    let details = &world.first().details;
    assert_eq!(
        details.get("req").and_then(|req| req.get("url")),
        Some(&json!(address)),
        "{details}"
    );
}

/// # Panics
///
/// Where another number of entries was read, or the reading failed.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) read$")]
fn entries_are_read(world: &mut ServerLogs, count: usize) {
    assert_eq!(world.entries().len(), count);
}

/// # Panics
///
/// Where an entry was read, or the reading failed.
#[then(expr = "no entry is read")]
fn no_entry_is_read(world: &mut ServerLogs) {
    let messages: Vec<&str> = world
        .entries()
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    assert!(messages.is_empty(), "Read: {messages:?}");
}

/// # Panics
///
/// Where the reading did not fail, or nothing was read.
#[then(expr = "the reading fails")]
fn the_reading_fails(world: &mut ServerLogs) {
    assert!(
        world
            .read
            .as_ref()
            .expect("Nothing has been read.")
            .is_err(),
        "The reading did not fail."
    );
}

/// # Panics
///
/// Where the journal answered every entry it held, or there is no journal.
#[then(expr = "the journal was not read to its end")]
fn the_journal_was_not_read_to_its_end(world: &mut ServerLogs) {
    assert!(
        !world.journal().was_read_to_its_end(),
        "The journal was read to its end."
    );
}

/// # Panics
///
/// Where the journal was not asked for the entries before `named`, in reverse, or was not asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the journal was asked for what it took before {string}")]
fn the_journal_was_asked_before(world: &mut ServerLogs, named: String) {
    let asked = world.journal().asked();
    assert!(
        asked.contains(&format!("--after-cursor={named}"))
            && asked.iter().any(|it| it == "--reverse"),
        "Asked: {asked:?}"
    );
}

/// The journal takes a moment in whole seconds since 1970, after an @, as every `journalctl`
/// does.
///
/// # Panics
///
/// Where the journal was not asked for what it took since `since`, or was not asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the journal was asked for what it took since {string}")]
fn the_journal_was_asked_since(world: &mut ServerLogs, since: String) {
    let expected = format!("--since=@{}", moment(&since).to_millis() / 1000);
    let asked = world.journal().asked();
    assert!(asked.contains(&expected), "Asked: {asked:?}");
}

/// # Panics
///
/// Where the journal was not asked for what it took until `until`, or was not asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the journal was asked for what it took until {string}")]
fn the_journal_was_asked_until(world: &mut ServerLogs, until: String) {
    let expected = format!("--until=@{}", moment(&until).to_millis() / 1000);
    let asked = world.journal().asked();
    assert!(asked.contains(&expected), "Asked: {asked:?}");
}

/// # Panics
///
/// Where the journal was asked for what it took since a moment, or was not asked.
#[then(expr = "the journal was not asked for a moment to start from")]
fn the_journal_was_not_asked_since(world: &mut ServerLogs) {
    let asked = world.journal().asked();
    assert!(
        !asked.iter().any(|it| it.starts_with("--since")),
        "Asked: {asked:?}"
    );
}
