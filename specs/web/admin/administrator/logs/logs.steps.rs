//! The page where an administrator reads the server's log (`logs.feature`), in a real browser. The
//! entries are filled in once the API has answered, so every step waits for what it looks at.
//!
//! The log is the journal the run keeps of what the site says (`support/running/journal.rs`), so an
//! entry a scenario needs is either one the site writes, for a request the scenario makes of it, or
//! one the scenario puts in the journal as the site's logger would have written it.

// The steps of each part of what is said, kept apart so that each can be read alone.
#[path = "support/logs/colours.rs"]
mod colours;
#[path = "support/logs/layout.rs"]
mod layout;
#[path = "support/logs/narrowing.rs"]
mod narrowing;
#[path = "support/logs/pages.rs"]
mod pages;
#[path = "support/logs/range.rs"]
mod range;
#[path = "support/logs/requests.rs"]
mod requests;
#[path = "support/logs/while_reading.rs"]
mod while_reading;

use cucumber::given;
use jiff::{SignedDuration, Timestamp};
use playwright_rs::{BoundingBox, Locator};
use serde_json::{Value, json};

use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::running::journal;
use crate::support::world::WebWorld;

// The numbers the logger writes its levels in. Written out here and not read from the site, so
// that a site that wrote them differently would not agree with the lines a scenario writes.
fn level_named(severity: &str) -> i64 {
    match severity {
        "Trace" => 10,
        "Debug" => 20,
        "Info" => 30,
        "Warn" => 40,
        "Error" => 50,
        "Fatal" => 60,
        other => panic!("There is no severity called {other}."),
    }
}

/// A moment as JavaScript's `toISOString` writes it: to the millisecond, in UTC.
fn iso(moment: Timestamp) -> String {
    moment.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

async fn text_soon(found: &Locator) -> Result<String, String> {
    attached_within(found, 100.0).await?;
    said(found.inner_text().await)
}

async fn box_soon(found: &Locator) -> Result<Option<BoundingBox>, String> {
    attached_within(found, 100.0).await?;
    said(found.bounding_box().await)
}

// An entry the journal holds as the site's logger would have written it, at the moment the
// scenario names, or now. A part the scenario leaves out arrives empty.
#[given(
    regex = r#"^the log has an entry "([^"]*)"(?: at the severity (\w+))?(?: written at "([^"]*)")?(?: written (\d+) hours? ago)?(?: for the request "([^"]*)")?(?: with the reference "([^"]*)")?$"#
)]
async fn the_log_has_an_entry(
    _world: &mut WebWorld,
    message: String,
    severity: String,
    written_at: String,
    hours_ago: String,
    request: String,
    reference: String,
) {
    let when = if written_at.is_empty() {
        let hours = hours_ago.parse().unwrap_or(0);
        Timestamp::now() - SignedDuration::from_hours(hours)
    } else {
        written_at
            .parse::<Timestamp>()
            .unwrap_or_else(|failure| panic!("\"{written_at}\" is not a moment: {failure}"))
    };
    // The page starts at Warn, so an entry whose severity a scenario does not name is Warn, or it
    // would be held and then not shown.
    let severity = if severity.is_empty() {
        "Warn"
    } else {
        &severity
    };
    let mut line = json!({
        "level": level_named(severity),
        "time": when.as_millisecond(),
        "msg": message,
    });
    if !request.is_empty() {
        line["reqId"] = Value::String(request);
    }
    if !reference.is_empty() {
        line["correlationId"] = Value::String(reference);
    }
    journal::hold(&line.to_string(), when.as_millisecond());
}

// A failure's line, as `errors.rs` writes it: what the failure carried is JSON in a string under
// `details`, the request's id among it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the log has an entry {string} whose details name the request {string}")]
fn the_log_has_an_entry_whose_details_name_the_request(
    _world: &mut WebWorld,
    message: String,
    request: String,
) {
    let now = Timestamp::now();
    let line = json!({
        "level": level_named("Warn"),
        "time": now.as_millisecond(),
        "msg": message,
        "details": json!({ "reqId": request }).to_string(),
    });
    journal::hold(&line.to_string(), now.as_millisecond());
}

/// The lines of the message a scenario is putting together, one step to a line.
#[derive(Default)]
struct MessageLines(Vec<String>);

/// The message whose lines the scenario has given.
///
/// # Panics
///
/// Where it has given none.
fn message_given(world: &WebWorld) -> String {
    world
        .kept::<MessageLines>()
        .expect("No line of a message has been given.")
        .0
        .join("\n")
}

/// Holds a line saying `message` at Warn, which the page starts at, whose failure is `failure`, as
/// `errors.rs` writes one: JSON in a string under `details`.
fn hold_failure(message: &str, failure: &Value) {
    let now = Timestamp::now();
    let line = json!({
        "level": level_named("Warn"),
        "time": now.as_millisecond(),
        "msg": message,
        "details": json!({ "err": failure }).to_string(),
    });
    journal::hold(&line.to_string(), now.as_millisecond());
}

#[given(expr = "a log message whose first line is {string}")]
fn a_log_message_whose_first_line_is(world: &mut WebWorld, line: String) {
    world.keep(MessageLines(vec![line]));
}

#[given(expr = "its second line is {string}")]
fn its_second_line_is(world: &mut WebWorld, line: String) {
    world.kept_mut::<MessageLines>().0.push(line);
}

#[given("the log has an entry that says the message")]
fn the_log_has_an_entry_that_says_the_message(world: &mut WebWorld) {
    let now = Timestamp::now();
    let line = json!({
        "level": level_named("Warn"),
        "time": now.as_millisecond(),
        "msg": message_given(world),
    });
    journal::hold(&line.to_string(), now.as_millisecond());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the log has an entry {string} whose failure says the message")]
fn the_log_has_an_entry_whose_failure_says_the_message(world: &mut WebWorld, message: String) {
    hold_failure(
        &message,
        &json!({ "message": message_given(world), "causes": [] }),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the log has an entry {string} whose failure names the file {string}")]
fn the_log_has_an_entry_whose_failure_names_the_file(
    _world: &mut WebWorld,
    message: String,
    file: String,
) {
    hold_failure(&message, &json!({ "message": file, "causes": [] }));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the log has an entry {string} whose failure says the message as a mail server ends its lines"
)]
fn the_log_has_an_entry_whose_failure_says_the_message_as_a_mail_server(
    world: &mut WebWorld,
    message: String,
) {
    let said = message_given(world).replace('\n', "\r\n");
    hold_failure(&message, &json!({ "message": said, "causes": [] }));
}

/// `count` entries, a millisecond apart, from the moment the step says or ending now, each saying which it is, at the severity
/// the step says, or Warn, which the page starts at.
#[given(
    regex = r#"^the log has (\d+) entries(?: at the severity (\w+))?(?: written from "([^"]*)")?$"#
)]
async fn the_log_has_so_many_entries(
    _world: &mut WebWorld,
    count: i64,
    severity: String,
    written_from: String,
) {
    let severity = if severity.is_empty() {
        "Warn"
    } else {
        &severity
    };
    let start = if written_from.is_empty() {
        Timestamp::now().as_millisecond() - count
    } else {
        written_from
            .parse::<Timestamp>()
            .unwrap_or_else(|failure| panic!("\"{written_from}\" is not a moment: {failure}"))
            .as_millisecond()
    };
    for each in 0..count {
        let when = start + each;
        let line = json!({
            "level": level_named(severity),
            "time": when,
            "msg": format!("Entry {each}"),
        });
        journal::hold(&line.to_string(), when);
    }
}

#[given("the log cannot be read")]
fn the_log_cannot_be_read(_world: &mut WebWorld) {
    journal::take_away();
}
