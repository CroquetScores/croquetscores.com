//! The server's log, read back from the journal that keeps the service's standard output, in a
//! namespace of the site's own (`journal_server_log.feature`).
//!
//! The journal is read by running `journalctl`, or whatever stands in for it, and reading what it
//! answers: an entry to a line, as JSON, newest first. Each entry carries what the service wrote,
//! as `MESSAGE`, which is a line of the site's logger (`log_lines`) where the site wrote it, and
//! something else where the service's standard error or systemd did. Only the site's lines are
//! entries of the log; the rest are passed over.
//!
//! The program is run afresh for each reading and stopped as soon as enough entries are found, so
//! that a reading of the newest two hundred does not read 90 days of the journal to its end.

use std::path::PathBuf;
use std::process::Stdio;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::logs::server_log::{
    LogEntry, LogFilter, ServerLog, Starting,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::is_whitespace;
use serde_json::{Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

use crate::logs::log_lines::severity_of;

/// The program the journal is read with where the settings name none.
pub const JOURNALCTL: &str = "journalctl";

/// The journal's namespace the site's service writes to (`LogNamespace=` in its unit,
/// server-setup.md §6).
pub const NAMESPACE: &str = "croquetscores";

// The moments furthest from 1970 that a time in milliseconds can name. A line's time beyond them is
// no time, and the journal's is used instead.
const LAST_MILLISECOND: f64 = 8.64e15;

// How long after a line is written the journal may take it, in seconds, with a great deal to spare.
const TAKEN_WITHIN: i64 = 60;

/// The log, read from the journal by `program`.
#[derive(Debug, Clone)]
pub struct JournalServerLog {
    program: PathBuf,
}

impl JournalServerLog {
    /// The log, read by running `program` as `journalctl` is run.
    #[must_use]
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }
}

/// What the journal is asked, for `filter`: the site's namespace, newest first, as JSON, from the
/// moment the filter asks for where it asks for one. A moment is given in whole seconds, rounded
/// down, since that is what every `journalctl` takes; an entry from the part of a second before it
/// is left out by when the line says it was written.
///
/// Where the filter starts from an entry, the journal is read from the one after it by the
/// journal's name for it, which an entry's id is: older with `--reverse`, and newer without, so
/// that the entries read are the nearest it either way. `journalctl` steps past the entry named
/// itself, and a name it cannot read is its failure. It refuses to be given both an entry and a
/// moment to start from, so where there is an entry the moment is left to the reading
/// (`taken_before`).
///
/// No moment before 1970 is asked for: `journalctl` cannot read one, and the journal holds nothing
/// from before then.
///
/// The moment the filter reads up to is asked for with a minute to spare, since the journal takes a
/// line after it is written; what was written too late is left out by when the line says it was.
#[must_use]
pub fn arguments(filter: &LogFilter) -> Vec<String> {
    let mut arguments = vec![
        format!("--namespace={NAMESPACE}"),
        "--output=json".to_owned(),
        "--output-fields=MESSAGE,__REALTIME_TIMESTAMP,__CURSOR".to_owned(),
    ];
    if !matches!(filter.starting, Starting::After(_)) {
        arguments.push("--reverse".to_owned());
    }
    arguments.push("--no-pager".to_owned());
    if let Starting::Before(entry) | Starting::After(entry) = &filter.starting {
        arguments.push(format!("--after-cursor={entry}"));
    } else if let Some(since) = filter.since {
        arguments.push(format!(
            "--since=@{}",
            since.to_millis().div_euclid(1000).max(0)
        ));
    }
    if let Some(until) = filter.until {
        arguments.push(format!(
            "--until=@{}",
            (until.to_millis().div_euclid(1000) + TAKEN_WITHIN).max(0)
        ));
    }
    arguments
}

// A link a reader was sent carries a signature that lets whoever holds it act as the reader, so it
// is not shown where an administrator reads the log: what follows `link=` in an address is left
// out, up to the next setting of the address, a space, or the quotation mark that ends what the
// address was written in. Looked for once along the text, so that a line of many links takes no
// longer to clean than its length.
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

// Cleaned value by value, and not as the finished text, so that a link is ended where its value
// ends and not where JSON happens to escape a quotation mark.
fn cleaned(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(without_links(&text)),
        Value::Array(values) => Value::Array(values.into_iter().map(cleaned).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(name, value)| (name, cleaned(value)))
                .collect(),
        ),
        other => other,
    }
}

// What an entry of the journal says was written. The journal gives it as an array of bytes where
// it holds a character that is not printable, and as nothing where what was written was too long
// for it to keep; bytes that are not text are not a line of the site's.
fn message_of(entry: &Map<String, Value>) -> Option<String> {
    match entry.get("MESSAGE")? {
        Value::String(text) => Some(text.clone()),
        Value::Array(values) => {
            let bytes = values
                .iter()
                .map(|value| value.as_u64().and_then(|byte| u8::try_from(byte).ok()))
                .collect::<Option<Vec<u8>>>()?;
            String::from_utf8(bytes).ok()
        }
        _ => None,
    }
}

// When the journal took the entry, which it says in microseconds, written as text.
fn taken_at(entry: &Map<String, Value>) -> Option<ReadOnlyDate> {
    let microseconds: i64 = entry.get("__REALTIME_TIMESTAMP")?.as_str()?.parse().ok()?;
    ReadOnlyDate::from_millis(microseconds.div_euclid(1000)).ok()
}

// Whether the journal took the entry it answered with `answered` before `since`. Read in reverse,
// everything after such an entry was taken before then too, and so was written before then.
fn taken_before(answered: &str, since: ReadOnlyDate) -> bool {
    serde_json::from_str::<Map<String, Value>>(answered)
        .ok()
        .and_then(|entry| taken_at(&entry))
        .is_some_and(|taken| taken < since)
}

// The moment a line says it was written, where it says one that is a moment.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a moment is cut to its millisecond once it is known to be in range"
)]
fn written_at(line: &Map<String, Value>) -> Option<ReadOnlyDate> {
    let time = line.get("time")?.as_f64()?;
    if !time.is_finite() || time.abs() > LAST_MILLISECOND {
        return None;
    }
    ReadOnlyDate::from_millis(time.trunc() as i64).ok()
}

// The number a line says its severity in, where it says one. A number that is not whole is read as
// the whole number below it, as the nearest severity below is.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a level is a small number, and one beyond what i64 holds is saturated, which is \
              still the most severe"
)]
fn level_in(line: &Map<String, Value>) -> Option<i64> {
    let level = line.get("level")?;
    level.as_i64().or_else(|| {
        level
            .as_f64()
            .filter(|level| level.is_finite())
            .map(|level| level.floor() as i64)
    })
}

/// The entry of the log a line of the journal's answer is, where it is one of the site's lines and
/// `filter` asks for it. Text is looked for as the reader typed it, in what the line says and in
/// the whole of it, in any case, and after any link is taken out, so that a link is never found.
#[must_use]
pub fn entry_of(answered: &str, filter: &LogFilter) -> Option<LogEntry> {
    let Ok(Value::Object(entry)) = serde_json::from_str::<Value>(answered) else {
        return None;
    };
    let id = entry.get("__CURSOR")?.as_str()?.to_owned();
    let message = message_of(&entry)?;
    let Ok(Value::Object(mut line)) = serde_json::from_str::<Value>(&message) else {
        return None;
    };
    // The site writes what a failure carried as JSON in a string (`errors.rs`), since a field of
    // a line is named when it is written. Read as what it holds, the request's id among it is
    // found as it is written in the request's other lines, and the page shows it as JSON.
    if let Some(Value::String(written)) = line.get("details")
        && let Ok(held) = serde_json::from_str::<Value>(written)
    {
        line.insert("details".to_owned(), held);
    }
    let level = level_in(&line)?;
    let said = line.get("msg")?.as_str()?.to_owned();
    let severity = severity_of(level);
    if filter.severity.is_some_and(|least| severity < least) {
        return None;
    }
    let written_at = written_at(&line).or_else(|| taken_at(&entry))?;
    if filter.since.is_some_and(|since| written_at < since)
        || filter.until.is_some_and(|until| written_at >= until)
    {
        return None;
    }
    let message = without_links(&said);
    let details = cleaned(Value::Object(line));
    if let Some(mentioning) = &filter.mentioning {
        let looked_for = mentioning.to_lowercase();
        if !message.to_lowercase().contains(&looked_for)
            && !details.to_string().to_lowercase().contains(&looked_for)
        {
            return None;
        }
    }
    Some(LogEntry {
        id,
        written_at,
        severity,
        message,
        details,
    })
}

#[async_trait]
impl ServerLog for JournalServerLog {
    /// The entries that match, the newest first.
    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure> {
        let mut found = Vec::new();
        if filter.limit == 0 {
            return Ok(found);
        }
        let mut journal = Command::new(&self.program)
            .args(arguments(filter))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|failure| -> Failure {
                format!(
                    "The journal could not be read with {}: {failure}",
                    self.program.display()
                )
                .into()
            })?;
        // Read beside the answer, so that a program that says a great deal on its standard error
        // is not left waiting for it to be read while this waits for its answer.
        let complaint = journal.stderr.take().map(|mut stderr| {
            tokio::spawn(async move {
                let mut said = String::new();
                let _ = stderr.read_to_string(&mut said).await;
                said
            })
        });
        let stdout = journal
            .stdout
            .take()
            .ok_or("The journal's answer could not be read.")?;
        let mut answer = BufReader::new(stdout);
        let mut line = Vec::new();
        let limit = usize::try_from(filter.limit).unwrap_or(usize::MAX);
        // The moment to stop at, where the journal could not be told it (`arguments`). After an
        // entry the journal is read forwards, away from it.
        let stop_at = filter
            .since
            .filter(|_| matches!(filter.starting, Starting::Before(_)));
        loop {
            line.clear();
            if answer.read_until(b'\n', &mut line).await? == 0 {
                break;
            }
            // `journalctl` answers in UTF-8, and gives what was written as bytes where it is not
            // text, so a line that is not text is not an entry.
            let Ok(text) = std::str::from_utf8(&line) else {
                continue;
            };
            if stop_at.is_some_and(|since| taken_before(text, since)) {
                let _ = journal.kill().await;
                return Ok(newest_first(found, filter));
            }
            if let Some(entry) = entry_of(text, filter) {
                found.push(entry);
                if found.len() >= limit {
                    // Enough: the rest of the journal is not read, and the program is stopped
                    // rather than left to write what nobody reads.
                    let _ = journal.kill().await;
                    return Ok(newest_first(found, filter));
                }
            }
        }
        let status = journal.wait().await?;
        if !status.success() {
            let said = match complaint {
                Some(complaint) => complaint.await.unwrap_or_default(),
                None => String::new(),
            };
            return Err(format!(
                "The journal could not be read: {} ended with {status}. {}",
                self.program.display(),
                said.trim()
            )
            .trim()
            .to_owned()
            .into());
        }
        Ok(newest_first(found, filter))
    }
}

// The entries after an entry are read oldest first, so that they are the nearest it, and are
// given back newest first, as every reading is.
fn newest_first(mut found: Vec<LogEntry>, filter: &LogFilter) -> Vec<LogEntry> {
    if matches!(filter.starting, Starting::After(_)) {
        found.reverse();
    }
    found
}
