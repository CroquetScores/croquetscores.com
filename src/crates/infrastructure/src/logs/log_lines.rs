//! The lines the server's logger writes (`journal_server_log.feature`).
//!
//! The logger is `tracing`, which is what the libraries the site stands on mostly write to already:
//! the database driver says what it does through it, so one logger hears the site and much of what
//! it is built from. The HTTP client writes to the older `log` instead, and is heard only once a
//! bridge from it is added where the logger is installed. What is here is the one thing `tracing`
//! leaves to whoever uses it, which is how a line is written.
//!
//! A line is written so that whatever reads it back from the journal (`journal_server_log`) reads
//! one kind of entry: an object on a line of its own, with `level` as the number the log writes a
//! severity in, `time` in milliseconds, `msg`, and whatever else the line was given to carry. A
//! name with a full stop in it, as `req.url` is, is carried, a `url` within `req`. The process
//! number and the machine's name are left out: there is one server, and the file it is written to
//! already says which.
//!
//! `tracing` has no severity above Error, so nothing is written at Fatal.

use std::fmt;
use std::sync::Arc;

use croquetscores_application::ports::logs::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::{Map, Number, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

/// What takes each line, whole, its ending too.
pub type Lines = Arc<dyn Fn(&str) + Send + Sync>;

/// Where the moment a line is written comes from.
pub type Clock = Arc<dyn Fn() -> ReadOnlyDate + Send + Sync>;

/// The number a line says a severity in, so that "this and more severe" is a comparison.
#[must_use]
pub fn level_of(severity: Severity) -> i64 {
    match severity {
        Severity::Trace => 10,
        Severity::Debug => 20,
        Severity::Info => 30,
        Severity::Warn => 40,
        Severity::Error => 50,
        Severity::Fatal => 60,
    }
}

/// The severity a number says. A number the log does not write in is read as the nearest below it,
/// so that a line from a newer logger is still shown rather than lost.
#[must_use]
pub fn severity_of(level: i64) -> Severity {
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

fn severity_of_level(level: Level) -> Severity {
    match level {
        Level::TRACE => Severity::Trace,
        Level::DEBUG => Severity::Debug,
        Level::INFO => Severity::Info,
        Level::WARN => Severity::Warn,
        Level::ERROR => Severity::Error,
    }
}

/// What writes each thing logged as a line.
#[derive(Clone)]
pub struct LogLines {
    least: Severity,
    now: Clock,
    lines: Lines,
}

impl std::fmt::Debug for LogLines {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LogLines")
            .field("least", &self.least)
            .finish_non_exhaustive()
    }
}

impl LogLines {
    /// A writer of every line as severe as `least` or more, each handed to `lines`.
    #[must_use]
    pub fn new(least: Severity, now: Clock, lines: Lines) -> Self {
        Self { least, now, lines }
    }
}

// Puts `value` where `name` says: at the name itself, or, for a name with full stops in it, within
// the object at each part before the last. Where a name is given both as a value and as an object
// to hold others, the one given later is what the line says, since it can only say one of them.
fn carry(fields: &mut Map<String, Value>, name: &str, value: Value) {
    match name.split_once('.') {
        None => {
            fields.insert(name.to_owned(), value);
        }
        Some((within, rest)) => {
            let held = fields
                .entry(within.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if !held.is_object() {
                *held = Value::Object(Map::new());
            }
            if let Value::Object(inner) = held {
                carry(inner, rest, value);
            }
        }
    }
}

// What an event carries, read into the line. `message` is what `tracing` calls what was said.
#[derive(Default)]
struct Carried {
    message: String,
    fields: Map<String, Value>,
}

impl Carried {
    fn take(&mut self, field: &Field, value: Value) {
        carry(&mut self.fields, field.name(), value);
    }
}

impl Visit for Carried {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            value.clone_into(&mut self.message);
        } else {
            self.take(field, Value::String(value.to_owned()));
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let written = format!("{value:?}");
        if field.name() == "message" {
            self.message = written;
        } else {
            self.take(field, Value::String(written));
        }
    }

    fn record_error(&mut self, field: &Field, value: &(dyn std::error::Error + 'static)) {
        self.take(field, Value::String(value.to_string()));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.take(field, Value::Bool(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.take(field, Value::Number(value.into()));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.take(field, Value::Number(value.into()));
    }

    // A number that is none, as a division by nought gives, has no way of being written in JSON,
    // and is written as nothing.
    fn record_f64(&mut self, field: &Field, value: f64) {
        self.take(
            field,
            Number::from_f64(value).map_or(Value::Null, Value::Number),
        );
    }
}

impl<S: Subscriber> Layer<S> for LogLines {
    fn enabled(&self, metadata: &Metadata<'_>, _context: Context<'_, S>) -> bool {
        severity_of_level(*metadata.level()) >= self.least
    }

    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let mut carried = Carried::default();
        event.record(&mut carried);
        // The line's own three last, so that nothing it was given to carry is taken for them.
        let mut line = carried.fields;
        line.insert(
            "level".to_owned(),
            Value::Number(level_of(severity_of_level(*event.metadata().level())).into()),
        );
        line.insert(
            "time".to_owned(),
            Value::Number((self.now)().to_millis().into()),
        );
        line.insert("msg".to_owned(), Value::String(carried.message));
        (self.lines)(&format!("{}\n", Value::Object(line)));
    }
}
