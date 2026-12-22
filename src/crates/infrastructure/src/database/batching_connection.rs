//! The writes of a piece of work, kept back and sent together (`batching_connection.feature`).
//!
//! Making the read models again is millions of writes, and what each costs is not the writing but
//! the asking: a round trip for every statement, when the database has nothing to wait for. A write
//! that has nothing to say in answer is kept back here and sent with the ones after it as one
//! message, and the work that made it goes on as though it had been sent.
//!
//! Nothing is reordered. Anything that is not a write sends what was kept back first, so it finds
//! what was written before it as it would have if each write had been sent when it was made.
//!
//! The message is one string, which carries no values beside it, so each write is sent with its
//! values written into it. That is done here and nowhere else, from what Postgres itself reads as a
//! value: a quotation mark, a backslash and a dollar sign in a name are a name. A write that is not
//! kept back is written the same way and sent on its own, so that a statement means the same
//! whether or not the work it is part of is batching.
//!
//! A write kept back is not sent as its text: Postgres would read and plan every one afresh, and on a
//! rebuild that took about as long as the round trips the batching saved. Its statement is prepared
//! once, the first time it is kept back, and each write of it is kept back as that statement
//! carried out with its values, written in as they would be in the statement itself. What was
//! prepared is let go when the batching ends, unless the work failed in a way that leaves nothing
//! more to be done in its transaction: then it is left on the connection, under a name never used
//! again, until the connection is closed.
//!
//! A write that is not kept back is sent as its text, and planned afresh each time, which cost about
//! a tenth of a millisecond a statement on a test machine. The site projecting the events it appends
//! accepts that, so that a statement means the same whether or not the work is batching, rather than
//! being written one way while the read models are made again and another way otherwise.
//!
//! The unit of work is what a piece of work writes through (`UnitOfWork::write`), and what holds
//! one of these for as long as the work is batching.

use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use futures::StreamExt;
use sqlx::{AssertSqlSafe, PgConnection};

/// Kept back at most this many writes, or this many bytes of them, before sending.
const MOST_WRITES: usize = 1000;
const MOST_BYTES: usize = 4 * 1024 * 1024;

// What tells one statement prepared here from another. Never reused, so that a statement left
// prepared by work that failed, which cannot let go of it, is never taken for another.
static NEXT_PREPARED: AtomicU64 = AtomicU64::new(0);

// What goes between two statements of a message. The break before the semicolon is so that a
// statement that ends in a comment does not take it into the comment.
const BETWEEN: &str = "\n;\n";

/// A value a write is given, to be written into its statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Nothing.
    Null,
    /// True or false.
    Boolean(bool),
    /// A whole number. One that is not whole is handed over as `Text`: every value is written
    /// without a type and takes the one its place asks for, so text that reads as a number is one.
    Number(i64),
    /// Text, and a number that is not whole.
    Text(String),
    /// A moment, as Postgres keeps a timestamp.
    Moment(ReadOnlyDate),
    /// Bytes, as Postgres keeps `bytea`.
    Bytes(Vec<u8>),
    /// A list, as Postgres keeps an array.
    List(Vec<Value>),
    /// Something with parts, as Postgres keeps JSON.
    Json(serde_json::Value),
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for Value {
    fn from(value: i32) -> Self {
        Self::Number(i64::from(value))
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Self {
        Self::Text(value.clone())
    }
}

impl<T: Clone + Into<Value>> From<&Option<T>> for Value {
    fn from(value: &Option<T>) -> Self {
        value.clone().into()
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<ReadOnlyDate> for Value {
    fn from(value: ReadOnlyDate) -> Self {
        Self::Moment(value)
    }
}

impl From<serde_json::Value> for Value {
    fn from(value: serde_json::Value) -> Self {
        Self::Json(value)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(values: Vec<T>) -> Self {
        Self::List(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

// Text as Postgres reads it in a statement: in quotation marks, with a quotation mark in it
// doubled, and where it has a backslash, each doubled and the whole marked as escaped, so that it
// is read the same whatever the database is set to make of a backslash. A null character is left
// out, since Postgres keeps none in text and would refuse the write, and the work with it
// (`batching_connection.feature`).
fn quoted(text: &str) -> String {
    let mut written = String::with_capacity(text.len() + 2);
    written.push('\'');
    for character in text.chars() {
        match character {
            '\'' => written.push_str("''"),
            '\\' => written.push_str("\\\\"),
            '\0' => {}
            other => written.push(other),
        }
    }
    written.push('\'');
    if text.contains('\\') {
        written.insert_str(0, " E");
    }
    written
}

// Something with parts as JSON writes it, with no null character in it. JSON writes one as an
// escape, "\u0000", which `quoted` does not see, and which Postgres refuses as it refuses the
// character. Only what was written with one is made again without it, since nearly nothing is.
fn json_text(value: &serde_json::Value) -> String {
    let written = value.to_string();
    if written.contains("\\u0000") {
        without_null_characters(value.clone()).to_string()
    } else {
        written
    }
}

/// `value` with every null character left out of its text and of the names of its parts, which
/// Postgres keeps in neither (`postgres/event_store.feature`). Two names that are the same once it
/// is left out are one part, holding what one of them said. The site's reader of bodies has the
/// same of its own (`requests/body.rs` in the web crate), which does not use this one.
#[must_use]
pub fn without_null_characters(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value as Json;
    match value {
        Json::String(text) if text.contains('\0') => Json::String(text.replace('\0', "")),
        Json::Array(each) => Json::Array(each.into_iter().map(without_null_characters).collect()),
        Json::Object(parts) => Json::Object(
            parts
                .into_iter()
                .map(|(name, part)| {
                    let name = if name.contains('\0') {
                        name.replace('\0', "")
                    } else {
                        name
                    };
                    (name, without_null_characters(part))
                })
                .collect(),
        ),
        other => other,
    }
}

fn hexadecimal(bytes: &[u8]) -> String {
    use fmt::Write;
    bytes.iter().fold(String::new(), |mut written, byte| {
        let _ = write!(written, "{byte:02x}");
        written
    })
}

// A list as Postgres writes one: each part in double quotes, with a quotation mark or a backslash
// in it made plain by a backslash before it, and a list in a list in braces of its own.
fn array_of(list: &[Value]) -> String {
    let parts: Vec<String> = list
        .iter()
        .map(|part| {
            let text = match part {
                Value::Null => return "NULL".to_owned(),
                Value::List(inner) => return array_of(inner),
                Value::Boolean(value) => value.to_string(),
                Value::Number(value) => value.to_string(),
                Value::Text(value) => value.clone(),
                Value::Moment(value) => value.to_iso_string(),
                // As Postgres writes bytes out, which it reads back the same.
                Value::Bytes(value) => format!("\\x{}", hexadecimal(value)),
                Value::Json(value) => json_text(value),
            };
            format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
        })
        .collect();
    format!("{{{}}}", parts.join(","))
}

/// What a value is, written into a statement as Postgres reads it.
///
/// A number and a boolean are written as text in quotation marks, as a bound parameter is sent: a
/// value Postgres has not been told the type of takes the one the place it is in asks for, so that
/// it is read as a number beside a number and as text beside text. It also puts no minus sign
/// against whatever is before it.
fn literal_of(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Boolean(value) => quoted(&value.to_string()),
        Value::Number(value) => quoted(&value.to_string()),
        Value::Text(value) => quoted(value),
        Value::Moment(value) => quoted(&value.to_iso_string()),
        Value::Bytes(value) => format!("decode('{}', 'hex')", hexadecimal(value)),
        Value::List(value) => quoted(&array_of(value)),
        Value::Json(value) => quoted(&json_text(value)),
    }
}

// Where the quotation that opens at `at` ends, just past its closing mark. It ends at the next mark
// that is not doubled, and in one written with an E before it, at the next that has no backslash
// before it.
fn end_of_quotation(text: &[u8], at: usize) -> usize {
    let mark = text[at];
    let escaping = mark == b'\'' && at > 0 && matches!(text[at - 1], b'e' | b'E');
    let mut end = at + 1;
    while end < text.len() {
        let escaped = escaping && text[end] == b'\\';
        let doubled = text[end] == mark && text.get(end + 1) == Some(&mark);
        if escaped || doubled {
            end += 2;
        } else if text[end] == mark {
            break;
        } else {
            end += 1;
        }
    }
    (end + 1).min(text.len())
}

// Where the comment between marks that opens at `at` ends. One may hold another.
fn end_of_comment(text: &[u8], at: usize) -> usize {
    let mut depth = 1;
    let mut end = at + 2;
    while end < text.len() && depth > 0 {
        if text[end] == b'/' && text.get(end + 1) == Some(&b'*') {
            depth += 1;
            end += 2;
        } else if text[end] == b'*' && text.get(end + 1) == Some(&b'/') {
            depth -= 1;
            end += 2;
        } else {
            end += 1;
        }
    }
    end.min(text.len())
}

/// A statement with each place for a value written as the value. A `$1` inside a quotation, a
/// quoted name, a comment or a dollar quote is the words it is, and is left as it is.
///
/// # Errors
///
/// `BatchingConnection.ValueNotGiven` for a place for a value that was not given, which is refused
/// here, where Postgres would have refused it, and not sent as nothing.
pub fn with_values_written(text: &str, values: &[Value]) -> Result<String, Failure> {
    // Read a byte at a time: every mark looked for is one byte, and no byte of a longer character
    // is ever taken for one, so what is copied between marks is copied whole.
    let bytes = text.as_bytes();
    let mut written = String::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        let here = bytes[at];
        let next = bytes.get(at + 1).copied();
        let end = match (here, next) {
            (b'-', Some(b'-')) => text[at..].find('\n').map_or(bytes.len(), |end| at + end),
            (b'/', Some(b'*')) => end_of_comment(bytes, at),
            (b'\'' | b'"', _) => end_of_quotation(bytes, at),
            (b'$', _) => {
                let digits = bytes[at + 1..]
                    .iter()
                    .take_while(|byte| byte.is_ascii_digit())
                    .count();
                if digits > 0 {
                    let place = &text[at + 1..at + 1 + digits];
                    let value = place
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| index.checked_sub(1))
                        .and_then(|index| values.get(index))
                        .ok_or_else(|| {
                            Refused::new(
                                "BatchingConnection.ValueNotGiven",
                                format!(
                                    "A statement names a place for value {place} and was given {}: {}",
                                    values.len(),
                                    start_of(text, 200)
                                ),
                            )
                        })?;
                    written.push_str(&literal_of(value));
                    at += 1 + digits;
                    continue;
                }
                // A dollar quote: a tag between two dollar signs, and everything up to the same
                // tag again. A tag is read as Postgres reads one, with digits after its first
                // character.
                let tag = bytes[at + 1..]
                    .iter()
                    .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
                    .count();
                if bytes.get(at + 1 + tag) == Some(&b'$') {
                    let opening = &text[at..at + tag + 2];
                    let after = at + opening.len();
                    text[after..]
                        .find(opening)
                        .map_or(bytes.len(), |close| after + close + opening.len())
                } else {
                    at + 1
                }
            }
            _ => at + 1,
        };
        // A mark is one byte, but what follows one that is not a mark may be a longer character.
        let end = (end..=bytes.len())
            .find(|end| text.is_char_boundary(*end))
            .unwrap_or(bytes.len());
        written.push_str(&text[at..end]);
        at = end;
    }
    Ok(written)
}

// The first `most` characters of `text`.
fn start_of(text: &str, most: usize) -> &str {
    text.char_indices()
        .nth(most)
        .map_or(text, |(end, _)| &text[..end])
}

/// Whether `text` is a statement that changes something, which is what may be kept back. One that
/// answers with rows is kept back as any other is: a write made here is handed no rows, so there
/// is nothing for it to wait for, and whoever wants the rows asks on the connection, which sends
/// what was kept back first.
#[must_use]
pub fn is_kept_back(text: &str) -> bool {
    let start = text.trim_start();
    let first: String = start
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>()
        .to_ascii_lowercase();
    matches!(first.as_str(), "insert" | "update" | "delete")
}

/// A write that failed, with the statement that caused it, which is what whoever made the write
/// has to be told: by the time it is sent the call that made it is long over.
#[derive(Debug)]
pub struct WriteFailed {
    statement: String,
    cause: sqlx::Error,
}

impl fmt::Display for WriteFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} In the statement: {}",
            self.cause,
            start_of(&self.statement, 300)
        )
    }
}

impl std::error::Error for WriteFailed {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// The failure a write that must change one row is to fail the work with when it does not.
pub type FailureOf = Box<dyn FnOnce() -> Failure + Send>;

// A write kept back: what is sent, and the write it is, with its values written in, which is what a
// failure names.
struct Kept {
    sent: String,
    written: String,
}

struct Expectation {
    // Which of the statements kept back, from the first, is meant to change one row.
    statement: usize,
    failure: FailureOf,
}

/// The writes kept back so far, and the statements prepared for them.
#[derive(Default)]
pub struct BatchingConnection {
    kept: Vec<Kept>,
    bytes: usize,
    expecting: Vec<Expectation>,
    // The name each statement was prepared as, by its text.
    prepared: HashMap<String, String>,
}

impl fmt::Debug for BatchingConnection {
    // How much is kept back and not what, which may hold what is personal.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BatchingConnection")
            .field("kept", &self.kept.len())
            .finish_non_exhaustive()
    }
}

impl BatchingConnection {
    /// Whether nothing is kept back.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Keeps back a write of `sql` with `values`, `written` being the write with its values written
    /// in, and sends what is kept back once there is enough of it.
    ///
    /// # Errors
    ///
    /// The database's failure to prepare the statement, naming the write; and whatever sending
    /// fails with.
    pub async fn keep(
        &mut self,
        connection: &mut PgConnection,
        sql: &str,
        values: &[Value],
        written: String,
    ) -> Result<(), Failure> {
        self.keep_expecting(connection, sql, values, written, None)
            .await
    }

    // Keeps back a write, held to `failure` where it is to change one row. The expectation is
    // noted only once the write is certain to be kept, at the place it is kept at, so that a
    // write whose statement could not be prepared leaves none behind for the next to be held to.
    async fn keep_expecting(
        &mut self,
        connection: &mut PgConnection,
        sql: &str,
        values: &[Value],
        written: String,
        failure: Option<FailureOf>,
    ) -> Result<(), Failure> {
        let sent = self.carried_out(connection, sql, values, &written).await?;
        if let Some(failure) = failure {
            self.expecting.push(Expectation {
                statement: self.kept.len(),
                failure,
            });
        }
        self.bytes += sent.len();
        self.kept.push(Kept { sent, written });
        if self.kept.len() >= MOST_WRITES || self.bytes >= MOST_BYTES {
            self.flush(connection).await?;
        }
        Ok(())
    }

    // The prepared statement of `sql` carried out with `values`, prepared here the first time.
    // Prepared at once rather than kept back, since preparing writes nothing, and a statement that
    // cannot be prepared is then refused by the call that made it.
    async fn carried_out(
        &mut self,
        connection: &mut PgConnection,
        sql: &str,
        values: &[Value],
        written: &str,
    ) -> Result<String, Failure> {
        let name = if let Some(name) = self.prepared.get(sql) {
            name.clone()
        } else {
            let name = format!(
                "batched_write_{}",
                NEXT_PREPARED.fetch_add(1, Ordering::Relaxed)
            );
            // Without a semicolon at the end, which would end the preparing before the statement.
            let statement = sql
                .trim_end_matches(|character: char| character.is_whitespace() || character == ';');
            sqlx::raw_sql(AssertSqlSafe(format!("prepare {name} as {statement}")))
                .execute(&mut *connection)
                .await
                .map_err(|cause| -> Failure {
                    Box::new(WriteFailed {
                        statement: written.to_owned(),
                        cause,
                    })
                })?;
            self.prepared.insert(sql.to_owned(), name.clone());
            name
        };
        if values.is_empty() {
            return Ok(format!("execute {name}"));
        }
        let values: Vec<String> = values.iter().map(literal_of).collect();
        Ok(format!("execute {name}({})", values.join(", ")))
    }

    /// Keeps back a write of `sql` with `values` that is to change exactly one row, and fails the
    /// work with `failure` when it does not, at the latest when what is kept back is sent.
    ///
    /// Which answer is this write's is told by its place among those kept back, so every write
    /// kept back is one statement: one that held two would be answered twice, and every write
    /// after it would be held to the answer before its own.
    ///
    /// # Errors
    ///
    /// As `keep` fails.
    pub async fn expecting_one_row(
        &mut self,
        connection: &mut PgConnection,
        sql: &str,
        values: &[Value],
        written: String,
        failure: FailureOf,
    ) -> Result<(), Failure> {
        self.keep_expecting(connection, sql, values, written, Some(failure))
            .await
    }

    /// Sends what was kept back, as one message.
    ///
    /// # Errors
    ///
    /// The failure of the message, naming the write that caused it, or the failure a write that was
    /// to change one row was given, where it did not.
    pub async fn flush(&mut self, connection: &mut PgConnection) -> Result<(), Failure> {
        if self.kept.is_empty() {
            return Ok(());
        }
        let kept = std::mem::take(&mut self.kept);
        let expecting = std::mem::take(&mut self.expecting);
        self.bytes = 0;
        // More than one statement to a message is answered with one answer for each. What is sent
        // is vouched for to the driver: every value in it was written in by `literal_of`.
        let joined = kept
            .iter()
            .map(|each| each.sent.as_str())
            .collect::<Vec<_>>()
            .join(BETWEEN);
        let mut answers = Vec::with_capacity(kept.len());
        {
            let mut answering = sqlx::raw_sql(AssertSqlSafe(joined)).execute_many(connection);
            while let Some(answer) = answering.next().await {
                match answer {
                    Ok(answer) => answers.push(answer),
                    Err(cause) => return Err(named_after(cause, kept, answers.len())),
                }
            }
        }
        for each in expecting {
            if answers
                .get(each.statement)
                .is_none_or(|answer| answer.rows_affected() != 1)
            {
                return Err((each.failure)());
            }
        }
        Ok(())
    }

    /// Lets go of every statement prepared for what was kept back, so that nothing is left on the
    /// connection once the batching is over.
    ///
    /// # Errors
    ///
    /// The database's failure, which is that of work that has already failed: nothing can be let go
    /// in a transaction that has.
    pub async fn let_go(&mut self, connection: &mut PgConnection) -> Result<(), Failure> {
        if self.prepared.is_empty() {
            return Ok(());
        }
        let statements: Vec<String> = std::mem::take(&mut self.prepared)
            .into_values()
            .map(|name| format!("deallocate {name}"))
            .collect();
        sqlx::raw_sql(AssertSqlSafe(statements.join(BETWEEN)))
            .execute(connection)
            .await?;
        Ok(())
    }
}

// The write whose failure failed the message: the one Postgres says it failed at, where it says
// where, which it does only of what it could not read; otherwise the one after those it answered,
// since it answers each statement in turn and stops at the first that fails.
fn named_after(cause: sqlx::Error, kept: Vec<Kept>, answered: usize) -> Failure {
    let position = cause
        .as_database_error()
        .and_then(|error| error.try_downcast_ref::<sqlx::postgres::PgDatabaseError>())
        .and_then(|error| match error.position() {
            Some(sqlx::postgres::PgErrorPosition::Original(position)) => Some(position),
            _ => None,
        });
    let failed = match position {
        // Postgres counts in characters, from one.
        Some(position) => {
            let mut from = 0;
            kept.iter().position(|each| {
                let to = from + each.sent.chars().count() + BETWEEN.len();
                let here = position.saturating_sub(1) < to;
                from = to;
                here
            })
        }
        None => Some(answered),
    };
    match failed.and_then(|at| kept.into_iter().nth(at)) {
        Some(Kept { written, .. }) => Box::new(WriteFailed {
            statement: written,
            cause,
        }),
        None => Box::new(cause),
    }
}
