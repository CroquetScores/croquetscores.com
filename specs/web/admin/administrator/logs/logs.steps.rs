//! The page where an administrator reads the server's log (`logs.feature`), in a real browser. The
//! entries are filled in once the API has answered, so every step waits for what it looks at.
//!
//! The log is the journal the run keeps of what the site says (`support/journal.rs`), so an entry
//! a scenario needs is either one the site writes, for a request the scenario makes of it, or one
//! the scenario puts in the journal as the site's logger would have written it.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use jiff::civil::DateTime;
use jiff::{SignedDuration, Timestamp};
use playwright_rs::protocol::{EmulateMediaOptions, FilterOptions, ReducedMotion};
use playwright_rs::{BoundingBox, Locator, WaitUntil};
use serde_json::{Value, json};
use tokio::sync::watch;

use crate::support::browser::with_scripting;
use crate::support::evaluate_with::evaluate_with;
use crate::support::http::client;
use crate::support::journal;
use crate::support::marks::is_marked;
use crate::support::page_reads::{attached_within, said};
use crate::support::pages::wait_for_address;
use crate::support::site::site;
use crate::support::tournament_page::retried;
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

// While the log is being read ---------------------------------------------------------------------

/// Says whether the log may be read, where a scenario has made it slow: the page's requests for it
/// wait until it says so.
struct SlowLog(watch::Sender<bool>);

// The page's request is held in the browser, before it reaches the site, for as long as the
// scenario wants, rather than the site being made slow for a time that a busy machine could
// outlast.
#[given("the log is slow to be read")]
async fn the_log_is_slow_to_be_read(world: &mut WebWorld) {
    let (let_through, held) = watch::channel(false);
    world
        .page()
        .route("**/api/site/logs*", move |route| {
            let mut held = held.clone();
            async move {
                // A scenario that ends without letting it through has closed the page that asked.
                if held.wait_for(|through| *through).await.is_err() {
                    return Ok(());
                }
                route.fallback(None).await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The log could not be made slow: {failure}"));
    world.keep(SlowLog(let_through));
}

#[when("the log has been read")]
async fn the_log_has_been_read(world: &mut WebWorld) {
    world
        .kept::<SlowLog>()
        .expect("The log was not slow to be read.")
        .0
        .send_replace(true);
    answered(world).await;
}

#[given("a browser that asks for less motion")]
async fn a_browser_that_asks_for_less_motion(world: &mut WebWorld) {
    world
        .page()
        .emulate_media(
            EmulateMediaOptions::builder()
                .reduced_motion(ReducedMotion::Reduce)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The browser could not ask for less motion: {failure}"));
}

fn reading(world: &WebWorld) -> Locator {
    world.page().locator("main .log-reading")
}

// Waited for, which "the page says" does not do, since the admin draws the page itself after it
// has loaded.
#[then(expr = "the page says it is {string}")]
async fn the_page_says_it_is(world: &mut WebWorld, expected: String) {
    let found = reading(world);
    let (found, expected) = (&found, &expected);
    retried(|| async move {
        let read = text_soon(found).await?;
        if read.trim() == *expected {
            Ok(())
        } else {
            Err(format!("The page says it is {read:?}."))
        }
    })
    .await;
}

#[then("the words shown while the log is being read are in the test locale")]
async fn the_words_shown_while_reading_are_in_the_test_locale(world: &mut WebWorld) {
    let found = reading(world);
    let found = &found;
    retried(|| async move {
        let read = text_soon(found).await?;
        if is_marked(read.trim()) {
            Ok(())
        } else {
            Err(format!("The words are {read:?}."))
        }
    })
    .await;
}

const WHEEL: &str = "main .log-reading-wheel";

/// Checks a wheel is drawn, and that it is turning, or is not, as `turning` says. Asked of what
/// the browser is running rather than of the style, since a style can name an animation that
/// does not exist, or that is over as soon as it begins.
///
/// # Panics
///
/// Where no wheel is drawn, or it never does as `turning` says.
async fn wheel_turns(world: &WebWorld, turning: bool) {
    let wheel = world.page().locator(WHEEL);
    let wheel = &wheel;
    retried(|| async move {
        if box_soon(wheel).await?.is_none_or(|drawn| drawn.width < 1.0) {
            return Err("No wheel is drawn.".to_owned());
        }
        let turns: bool = evaluate_with(
            world.page(),
            r#"(selector) => {
              const wheel = document.querySelector(selector);
              return wheel !== null &&
                wheel.getAnimations().some((each) => each.playState === "running");
            }"#,
            &WHEEL,
        )
        .await;
        if turns == turning {
            Ok(())
        } else {
            Err(format!("Whether the wheel turns is {turns}."))
        }
    })
    .await;
}

#[then("the page shows a spinning wheel")]
async fn the_page_shows_a_spinning_wheel(world: &mut WebWorld) {
    wheel_turns(world, true).await;
}

#[then("the page shows a wheel that is still")]
async fn the_page_shows_a_wheel_that_is_still(world: &mut WebWorld) {
    wheel_turns(world, false).await;
}

// Looked for once the page has answered, which the step before it waits for.
#[then("the page shows no wheel")]
async fn the_page_shows_no_wheel(world: &mut WebWorld) {
    let count = world
        .page()
        .locator(WHEEL)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page shows a wheel.");
}

// Not waited for an answer, as the step without "yet" is, since there is none while the log is
// being read.
#[then("the page does not yet say there are no log entries")]
async fn the_page_does_not_yet_say_there_are_none(world: &mut WebWorld) {
    let count = says_none(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page says there are no log entries.");
}

// Requests whose lines are read ----------------------------------------------------------------

/// The request id a line carries: its own, where it is a line of the request's, or among what a
/// failure carried, which the site writes as JSON in a string under `details`.
fn request_in(line: &Value) -> Option<String> {
    let carried = line
        .get("details")
        .and_then(Value::as_str)
        .and_then(|details| serde_json::from_str::<Value>(details).ok());
    line.get("reqId")
        .or_else(|| carried.as_ref().and_then(|details| details.get("reqId")))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// The request id the site wrote a line saying `message` for, the newest such, where `found` also
/// holds of the line.
fn request_of(lines: &[Value], message: &str, found: impl Fn(&Value) -> bool) -> Option<String> {
    lines
        .iter()
        .rev()
        .filter(|line| line.get("msg").and_then(Value::as_str) == Some(message))
        .find(|line| found(line))
        .and_then(request_in)
}

/// Waits until the journal holds a line saying `message` of which `found` holds, and the line the
/// site writes once that line's request is answered, since the site writes them as it goes and
/// the run hears them a moment later. Answers the request's id.
///
/// # Panics
///
/// Where the journal does not hold them within a few seconds.
async fn logged_whole(message: &str, found: impl Fn(&Value) -> bool) -> String {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let lines = journal::lines();
        if let Some(request) = request_of(&lines, message, &found)
            && request_of(&lines, "request completed", |line| {
                request_in(line).as_deref() == Some(request.as_str())
            })
            .is_some()
        {
            return request;
        }
        assert!(
            Instant::now() < until,
            "The journal does not hold \"{message}\" and its request's end: {lines:?}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[given("the home page has been asked for")]
async fn the_home_page_has_been_asked_for(_world: &mut WebWorld) {
    let answer = client()
        .get(format!("{}/", site().await.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The home page was not answered: {failure}"));
    assert_eq!(
        answer.status().as_u16(),
        200,
        "The home page was not given."
    );
    logged_whole("incoming request", |line| {
        line.pointer("/req/url").and_then(Value::as_str) == Some("/")
    })
    .await;
}

// Sent as a page of another site makes a reader's browser send it, which the site refuses and
// logs at Warn (cross_site.feature), with the request's id, between the lines it writes of every
// request at Info.
#[given("the register page has been sent a form from another site")]
async fn the_register_page_has_been_sent_a_form_from_another_site(_world: &mut WebWorld) {
    client()
        .post(format!("{}/account/register", site().await.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .header("sec-fetch-site", "cross-site")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("emailAddress=someone%40example.com&termsOfUse=on")
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The register page was not answered: {failure}"));
    logged_whole("Request failed", |_| true).await;
}

// The id alone, as an administrator copies it from the entry's details: no name the site gives a
// request is found within another's (`requests/log.feature`), so it needs nothing around it. The
// journal here holds only the names of the site under test.
#[when(expr = "the request's id of the entry {string} is entered to look up")]
async fn the_requests_id_of_the_entry_is_entered(world: &mut WebWorld, message: String) {
    let request = request_of(&journal::lines(), &message, |_| true)
        .unwrap_or_else(|| panic!("The journal holds no \"{message}\" with a request's id."));
    text(world)
        .fill(&request, None)
        .await
        .unwrap_or_else(|failure| panic!("\"{request}\" could not be entered: {failure}"));
}

fn entries(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main ul.log-entries > li > details.log-entry")
}

fn first(world: &WebWorld) -> Locator {
    entries(world).first()
}

async fn messages_of(world: &WebWorld) -> Result<Vec<String>, String> {
    said(
        entries(world)
            .locator(".log-entry-message")
            .all_inner_texts()
            .await,
    )
}

/// Waits until the page has answered: with entries, with none, or refused.
///
/// # Panics
///
/// Where it never does.
async fn answered(world: &WebWorld) {
    let shown = world
        .page()
        .locator("main ul.log-entries, main [data-none], main [data-refused]");
    let shown = &shown;
    retried(|| async move {
        let count = said(shown.count().await)?;
        if count > 0 {
            Ok(())
        } else {
            Err("The page has not answered.".to_owned())
        }
    })
    .await;
}

#[then(expr = "no entry says {string}")]
async fn no_entry_says(world: &mut WebWorld, unexpected: String) {
    answered(world).await;
    let messages = messages_of(world)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert!(
        !messages.contains(&unexpected),
        "An entry says {unexpected}: {messages:?}"
    );
}

// The address as the entry's details show it, pretty-printed, its closing quotation mark too, so
// that "/" is not found in every address that begins with it.
fn address_shown(address: &str) -> String {
    format!("\"url\": {}", json!(address))
}

/// The entries saying `words` that were for a request to `address`.
fn entries_for(world: &WebWorld, words: &str, address: &str) -> Locator {
    entry_saying(world, words).filter(FilterOptions::default().has_text(address_shown(address)))
}

#[when(expr = "the entry {string} for the address {string} is pressed")]
async fn the_entry_for_the_address_is_pressed(
    world: &mut WebWorld,
    words: String,
    address: String,
) {
    let found = entries_for(world, &words, &address).first();
    let found = &found;
    retried(|| async move { attached_within(found, 100.0).await }).await;
    found
        .locator("summary")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The entry could not be pressed: {failure}"));
    world.keep(Pressed { words, address });
}

/// The entry a scenario pressed, by what it says and the address it was for.
struct Pressed {
    words: String,
    address: String,
}

/// Checks the details of the entry the scenario pressed are shown and include `expected`.
///
/// # Panics
///
/// Where no entry was pressed, or its details never show `expected`.
async fn pressed_details_include(world: &WebWorld, expected: &str) {
    let Pressed { words, address } = world.kept::<Pressed>().expect("No entry was pressed.");
    let details = entries_for(world, words, address)
        .first()
        .locator(".log-entry-details");
    let details = &details;
    retried(|| async move {
        if !said(details.is_visible().await)? {
            return Err("The details are hidden.".to_owned());
        }
        let read = text_soon(details).await?;
        if read.contains(expected) {
            Ok(())
        } else {
            Err(format!("The details say {read:?}."))
        }
    })
    .await;
}

#[then(expr = "its details include the address {string}")]
async fn its_details_include_the_address(world: &mut WebWorld, address: String) {
    pressed_details_include(world, &address_shown(&address)).await;
}

// Where the request came from is whatever address the run's requests come from, so it is read as
// being said and not as what it is.
#[then("its details include where the request came from")]
async fn its_details_include_where_the_request_came_from(world: &mut WebWorld) {
    pressed_details_include(world, "\"remoteAddress\": \"").await;
}

#[then(expr = "no entry is for the address {string}")]
async fn no_entry_is_for_the_address(world: &mut WebWorld, address: String) {
    answered(world).await;
    let count = entries(world)
        .filter(FilterOptions::default().has_text(address_shown(&address)))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "An entry is for {address}.");
}

#[then("the page says the log cannot be read")]
async fn the_page_says_the_log_cannot_be_read(world: &mut WebWorld) {
    let refused = world
        .page()
        .locator("main [data-refused=\"LogEntries.Unreadable\"]");
    let refused = &refused;
    // Its words and not only its code, since a refusal the admin has no words for has its code all
    // the same.
    retried(|| async move {
        let shown = text_soon(refused).await?;
        if shown == "The log cannot be read." {
            Ok(())
        } else {
            Err(format!("The page says {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "the first entry says {string}")]
async fn the_first_entry_says(world: &mut WebWorld, expected: String) {
    let found = first(world).locator(".log-entry-message");
    let (found, expected) = (&found, &expected);
    retried(|| async move {
        let read = text_soon(found).await?;
        if read == *expected {
            Ok(())
        } else {
            Err(format!("The first entry says {read:?}."))
        }
    })
    .await;
}

// For where the entry is one of several: at Trace the page also shows what the site itself logs
// of the requests it is asked for, which are newer than the entry a scenario wrote and so come
// before it, once they have been kept (a second after the first of them is written, so only when
// the scenario is slow).
#[then(expr = "an entry says {string}")]
async fn an_entry_says(world: &mut WebWorld, expected: String) {
    let (world, expected) = (&*world, &expected);
    retried(|| async move {
        let messages = messages_of(world).await?;
        if messages.contains(expected) {
            Ok(())
        } else {
            Err(format!("The entries say {messages:?}, and not {expected}."))
        }
    })
    .await;
}

#[then(expr = "the first entry's severity is {string}")]
async fn the_first_entrys_severity_is(world: &mut WebWorld, severity: String) {
    let found = first(world).locator(".log-entry-severity");
    let (found, severity) = (&found, &severity);
    retried(|| async move {
        let read = text_soon(found).await?;
        if read == *severity {
            Ok(())
        } else {
            Err(format!("The first entry's severity is {read:?}."))
        }
    })
    .await;
}

// Found by what it says and not by where it comes: the site writes entries of its own at the
// moment it is run, which are newer than any a scenario gives a past moment, and so can come
// before it when the machine is busy.
fn entry_saying(world: &WebWorld, words: &str) -> Locator {
    entries(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(".log-entry-message")
                .get_by_text(words, true),
        ),
    )
}

#[then(expr = "the entry {string} was written at {string}")]
async fn the_entry_was_written_at(world: &mut WebWorld, words: String, moment: String) {
    let expected = iso(moment
        .parse::<Timestamp>()
        .unwrap_or_else(|failure| panic!("\"{moment}\" is not a moment: {failure}")));
    let found = entry_saying(world, &words)
        .first()
        .locator("time.log-entry-written");
    let (found, expected) = (&found, &expected);
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.get_attribute("datetime").await)?;
        if read.as_deref() == Some(expected.as_str()) {
            Ok(())
        } else {
            Err(format!("The entry was written at {read:?}."))
        }
    })
    .await;
}

#[then(expr = "the entry {string} comes before the entry {string}")]
async fn the_entry_comes_before_the_entry(world: &mut WebWorld, sooner: String, later: String) {
    let (world, sooner, later) = (&*world, &sooner, &later);
    retried(|| async move {
        let messages = messages_of(world).await?;
        let at = |words: &String| messages.iter().position(|each| each == words);
        match (at(sooner), at(later)) {
            (Some(one), Some(other)) if one < other => Ok(()),
            _ => Err(format!("The entries say {messages:?}.")),
        }
    })
    .await;
}

// Compared by where they are drawn rather than by their order in the page's source, which is what
// a reader's eye follows only as far as the layout lets it: the severity, the moment and the id
// from left to right, and what it said after them, beside them or below.
#[then(
    "the first entry shows its severity, when it was written, its request's id and what it said, in that order"
)]
async fn the_first_entry_shows_its_columns_in_order(world: &mut WebWorld) {
    let entry = first(world);
    let found = [
        entry.locator(".log-entry-severity"),
        entry.locator("time.log-entry-written"),
        entry.locator(".log-entry-request"),
        entry.locator(".log-entry-message"),
    ];
    let found = &found;
    retried(|| async move {
        let mut drawn = Vec::new();
        for each in found {
            drawn.push(box_soon(each).await?.ok_or("Not drawn.")?);
        }
        let [severity, written, request, message] = drawn.as_slice() else {
            return Err("Not drawn.".to_owned());
        };
        if severity.x >= written.x {
            Err(format!("The severity is not before when it was written: {severity:?}, {written:?}."))
        } else if written.x >= request.x {
            Err(format!("When it was written is not before the request's id: {written:?}, {request:?}."))
        } else if message.x <= request.x && message.y < severity.y + severity.height - 1.0 {
            Err(format!("What it said is neither after the request's id nor below: {request:?}, {message:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the entry {string} shows it was written at {string}")]
async fn the_entry_shows_it_was_written_at(world: &mut WebWorld, words: String, shown: String) {
    let found = entry_saying(world, &words)
        .first()
        .locator("time.log-entry-written");
    let (found, shown) = (&found, &shown);
    retried(|| async move {
        let read = text_soon(found).await?;
        if read == *shown {
            Ok(())
        } else {
            Err(format!("The entry shows it was written at {read:?}."))
        }
    })
    .await;
}

async fn first_request_is(world: &WebWorld, expected: &str) {
    let found = first(world).locator(".log-entry-request");
    let found = &found;
    retried(|| async move {
        let read = text_soon(found).await?;
        if read.trim() == expected {
            Ok(())
        } else {
            Err(format!("The first entry's request's id is {read:?}."))
        }
    })
    .await;
}

#[then(expr = "the first entry's request's id is {string}")]
async fn the_first_entrys_request_is(world: &mut WebWorld, expected: String) {
    first_request_is(world, &expected).await;
}

#[then("the first entry's request's id is empty")]
async fn the_first_entrys_request_is_empty(world: &mut WebWorld) {
    first_request_is(world, "").await;
}

#[then(expr = "the first entry's request's id links to {string}")]
async fn the_first_entrys_request_links_to(world: &mut WebWorld, address: String) {
    let found = first(world).locator(".log-entry-request a");
    let (found, address) = (&found, &address);
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.get_attribute("href").await)?;
        if read.as_deref() == Some(address.as_str()) {
            Ok(())
        } else {
            Err(format!("The request's id links to {read:?}."))
        }
    })
    .await;
}

// The admin opens the link in place, and the page asks for the entries again, so the steps after
// it wait for what they look at.
#[when(expr = "the request's id of the entry {string} is pressed")]
async fn the_requests_id_of_the_entry_is_pressed(world: &mut WebWorld, words: String) {
    let found = entry_saying(world, &words)
        .first()
        .locator(".log-entry-request a");
    let found = &found;
    retried(|| async move { attached_within(found, 100.0).await }).await;
    found
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The request's id could not be pressed: {failure}"));
}

#[then(expr = "the address's search is the request's id of the entry {string} from Trace")]
async fn the_addresss_search_is_the_request(world: &mut WebWorld, words: String) {
    let request = request_of(&journal::lines(), &words, |_| true)
        .unwrap_or_else(|| panic!("The journal holds no \"{words}\" with a request's id."));
    // The range before it is the one the page was opened with, which is now or a minute ago.
    let narrowed = format!("&severity=Trace&text={request}");
    wait_for_address(world.page(), |url| {
        let search = search_of(url);
        search.starts_with("?from=") && search.ends_with(&narrowed)
    })
    .await;
}

#[when("the first entry is pressed")]
async fn the_first_entry_is_pressed(world: &mut WebWorld) {
    first(world)
        .locator("summary")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The first entry could not be pressed: {failure}"));
}

#[then(expr = "the first entry's details include {string}")]
async fn the_first_entrys_details_include(world: &mut WebWorld, words: String) {
    let details = first(world).locator(".log-entry-details");
    let (details, words) = (&details, &words);
    retried(|| async move {
        if !said(details.is_visible().await)? {
            return Err("The details are hidden.".to_owned());
        }
        let read = text_soon(details).await?;
        if read.contains(words.as_str()) {
            Ok(())
        } else {
            Err(format!("The details say {read:?}."))
        }
    })
    .await;
}

/// Checks `lower` is drawn on the line straight below `upper` within `found`. Asked of where the
/// words are drawn, since the text holds the line break whether or not it is shown, and of the
/// text between them, since on a phone a long line can wrap there with no line break in it.
///
/// # Panics
///
/// Where it never is.
async fn drawn_on_the_line_below(found: &Locator, lower: &str, upper: &str) {
    let words = json!([upper, lower]);
    let words = &words;
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let lines: f64 = said(
            found
                .evaluate(
                    r#"(found, words) => {
                      const written = found.textContent;
                      const between = written.slice(
                        written.indexOf(words[0]) + words[0].length,
                        written.indexOf(words[1]),
                      );
                      if (!between.includes("\n")) return -1;
                      const drawn = words.map((each) => {
                        const text = found.firstChild;
                        const at = text?.data?.indexOf(each) ?? -1;
                        if (at < 0) return undefined;
                        const range = document.createRange();
                        range.setStart(text, at);
                        range.setEnd(text, at + each.length);
                        return range.getBoundingClientRect();
                      });
                      if (drawn.some((each) => each === undefined || each.height === 0)) return -1;
                      const line = parseFloat(getComputedStyle(found).lineHeight);
                      return (drawn[1].top - drawn[0].top) / line;
                    }"#,
                    Some(words),
                )
                .await,
        )?;
        if (lines - 1.0).abs() < 0.25 {
            Ok(())
        } else {
            Err(format!(
                "{lower:?} is {lines} lines below {upper:?}, or has no line break before it."
            ))
        }
    })
    .await;
}

#[then(expr = "the first entry's message shows {string} on the line below {string}")]
async fn the_first_entrys_message_shows_on_the_line_below(
    world: &mut WebWorld,
    lower: String,
    upper: String,
) {
    let message = first(world).locator(".log-entry-message");
    drawn_on_the_line_below(&message, &lower, &upper).await;
}

#[then(expr = "the first entry's details show {string} on the line below {string}")]
async fn the_first_entrys_details_show_on_the_line_below(
    world: &mut WebWorld,
    lower: String,
    upper: String,
) {
    let details = first(world).locator(".log-entry-details");
    drawn_on_the_line_below(&details, &lower, &upper).await;
}

#[then("the first entry's details do not write out a line break")]
async fn the_first_entrys_details_do_not_write_out_a_line_break(world: &mut WebWorld) {
    let details = first(world).locator(".log-entry-details");
    let details = &details;
    retried(|| async move {
        let read = text_soon(details).await?;
        // Details that are hidden read as nothing, which would hold no line break either.
        if !read.is_empty() && !read.contains(r"\n") && !read.contains(r"\r") {
            Ok(())
        } else {
            Err(format!("The details say {read:?}."))
        }
    })
    .await;
}

// The details are JSON, so the file's backslash is shown as the two that JSON writes it with.
#[then(expr = "the first entry's details show the file {string} on one line")]
async fn the_first_entrys_details_show_the_file_on_one_line(world: &mut WebWorld, file: String) {
    the_first_entrys_details_include(world, Value::String(file).to_string()).await;
}

/// Waits for exactly one entry to be drawn, which is when the page has answered.
///
/// # Panics
///
/// Where it never is.
async fn one_entry_drawn(world: &WebWorld) {
    retried(|| async move {
        let count = said(entries(world).count().await)?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The page shows {count} entries."))
        }
    })
    .await;
}

// Looked for once the entry is drawn, so that a page not yet drawn is not taken for one whose
// entries are hidden.
#[then("the first entry's details are hidden")]
async fn the_first_entrys_details_are_hidden(world: &mut WebWorld) {
    one_entry_drawn(world).await;
    let visible = first(world)
        .locator(".log-entry-details")
        .is_visible()
        .await
        .unwrap_or_else(|failure| panic!("The details could not be looked at: {failure}"));
    assert!(!visible, "The details are shown.");
}

fn says_none(world: &WebWorld) -> Locator {
    world.page().locator("main [data-none]")
}

#[then("the page says there are no log entries")]
async fn the_page_says_there_are_no_log_entries(world: &mut WebWorld) {
    let none = says_none(world);
    let none = &none;
    retried(|| async move {
        let count = said(none.count().await)?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The page says there are none {count} times."))
        }
    })
    .await;
}

// Looked for once the page has answered, so that a page not yet drawn is not taken for one that
// does not say it.
#[then("the page does not say there are no log entries")]
async fn the_page_does_not_say_there_are_no_log_entries(world: &mut WebWorld) {
    answered(world).await;
    let count = says_none(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page says there are no log entries.");
}

// The range --------------------------------------------------------------------------------------

// The browser is made again with the time zone, since that is fixed when it is made.
#[given(expr = "a browser in the time zone {string}")]
async fn a_browser_in_the_time_zone(world: &mut WebWorld, time_zone: String) {
    world.time_zone = Some(time_zone);
    with_scripting(world, None).await;
}

/// The box the range starts in, From, or ends in, To, as the step names it.
fn range_box(world: &WebWorld, end: &str) -> Locator {
    world.page().locator(format!(
        "main form.log-narrowing input[name={}]",
        end.to_lowercase()
    ))
}

#[then(regex = r#"^(From|To) is "([^"]*)"$"#)]
async fn the_range_is(world: &mut WebWorld, end: String, expected: String) {
    holds(&range_box(world, &end), &expected).await;
}

#[when(regex = r#"^(From|To) is entered as "([^"]*)"$"#)]
async fn the_range_is_entered(world: &mut WebWorld, end: String, entered: String) {
    range_box(world, &end)
        .fill(&entered, None)
        .await
        .unwrap_or_else(|failure| panic!("{end} could not be entered: {failure}"));
}

#[when(regex = r"^(From|To) is emptied$")]
async fn the_range_is_emptied(world: &mut WebWorld, end: String) {
    range_box(world, &end)
        .fill("", None)
        .await
        .unwrap_or_else(|failure| panic!("{end} could not be emptied: {failure}"));
}

/// What the box From or To holds, once it is drawn, as a date and a time on no clock.
async fn date_in(found: &Locator) -> Result<DateTime, String> {
    attached_within(found, 100.0).await?;
    let read = said(found.input_value(None).await)?;
    DateTime::strptime("%Y-%m-%dT%H:%M", &read)
        .map_err(|failure| format!("It holds {read:?}: {failure}"))
}

/// The zone the page keeps its times on.
fn sydney() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get("Australia/Sydney").expect("Sydney's time zone")
}

// The minute may have turned since the page was opened, so the one before will do as well.
#[then("To is the minute it is in Sydney")]
async fn to_is_now(world: &mut WebWorld) {
    let found = range_box(world, "To");
    let found = &found;
    retried(|| async move {
        let holds = date_in(found).await?;
        let now = Timestamp::now();
        let could_be = [now, now - SignedDuration::from_mins(1)].map(|at| {
            at.to_zoned_datetime(sydney())
                .strftime("%Y-%m-%dT%H:%M")
                .to_string()
        });
        let shown = holds.strftime("%Y-%m-%dT%H:%M").to_string();
        if could_be.contains(&shown) {
            Ok(())
        } else {
            Err(format!("To is {shown}, and it is {}.", could_be[0]))
        }
    })
    .await;
}

// As time passes and not as the clock reads, so that it holds on the days the clocks change.
#[then("From is 24 hours before To")]
async fn from_is_a_day_before_to(world: &mut WebWorld) {
    let (from, to) = (range_box(world, "From"), range_box(world, "To"));
    let (from, to) = (&from, &to);
    retried(|| async move {
        let (from, to) = (date_in(from).await?, date_in(to).await?);
        let moment = |at: DateTime| {
            sydney()
                .to_timestamp(at)
                .map_err(|failure| failure.to_string())
        };
        let apart = moment(to)?.duration_since(moment(from)?);
        if apart == SignedDuration::from_hours(24) {
            Ok(())
        } else {
            Err(format!("From is {from} and To is {to}."))
        }
    })
    .await;
}

#[then("the page says the range ends before it starts")]
async fn the_page_says_the_range_ends_before_it_starts(world: &mut WebWorld) {
    let found = world
        .page()
        .locator("main [data-refused=\"LogEntries.EndsBeforeItStarts\"]");
    let found = &found;
    retried(|| async move {
        let shown = text_soon(found).await?;
        if shown == "The range ends before it starts." {
            Ok(())
        } else {
            Err(format!("The page says {shown:?}."))
        }
    })
    .await;
}

#[then(regex = r"^(From|To) is in the severity's row$")]
async fn the_range_is_in_the_severitys_row(world: &mut WebWorld, end: String) {
    same_row_as_severity(world, &range_box(world, &end)).await;
}

#[then(regex = r"^(From|To)'s label is in the test locale$")]
async fn the_ranges_label_is_in_the_test_locale(world: &mut WebWorld, end: String) {
    let found = world.page().locator(format!(
        "main form.log-narrowing label:has(input[name={}])",
        end.to_lowercase()
    ));
    let found = &found;
    retried(|| async move {
        let shown = text_soon(found).await?;
        if is_marked(shown.trim()) {
            Ok(())
        } else {
            Err(format!("The label says {shown:?}."))
        }
    })
    .await;
}

// Narrowing --------------------------------------------------------------------------------------

fn severity(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing select[name=severity]")
}

fn text(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing input[name=text]")
}

/// Checks again and again that the field `found` holds `expected`.
///
/// # Panics
///
/// Where it never does.
async fn holds(found: &Locator, expected: &str) {
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.input_value(None).await)?;
        if read == expected {
            Ok(())
        } else {
            Err(format!("It holds {read:?}."))
        }
    })
    .await;
}

#[then(expr = "the severity is {string}")]
async fn the_severity_is(world: &mut WebWorld, chosen: String) {
    holds(&severity(world), &chosen).await;
}

#[when(expr = "the severity {string} is chosen")]
async fn the_severity_is_chosen(world: &mut WebWorld, chosen: String) {
    severity(world)
        .select_option(chosen.as_str(), None)
        .await
        .unwrap_or_else(|failure| panic!("The severity {chosen} could not be chosen: {failure}"));
}

#[when(expr = "{string} is entered to look up")]
async fn is_entered_to_look_up(world: &mut WebWorld, entered: String) {
    text(world)
        .fill(&entered, None)
        .await
        .unwrap_or_else(|failure| panic!("\"{entered}\" could not be entered: {failure}"));
}

// The form is sent to the server, so the page that answers is a new one; the steps after it wait
// for what they look at, which the old page cannot give.
#[when("the Show button is pressed")]
async fn the_show_button_is_pressed(world: &mut WebWorld) {
    show(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Show could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(Some(WaitUntil::Load))
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

/// The search of `url` as a feature writes it: a colon in it as itself, where a browser that sends
/// a form writes it `%3A`.
fn search_of(url: &url::Url) -> String {
    url.query()
        .map_or_default(|query| format!("?{}", query.replace("%3A", ":")))
}

#[then(expr = "the address's search is {string}")]
async fn the_addresss_search_is(world: &mut WebWorld, search: String) {
    wait_for_address(world.page(), |url| search_of(url) == search).await;
}

// Given time to have moved, since a form that was sent would change the address only once the
// server had answered it.
#[then(expr = "the address's search is still {string}")]
async fn the_addresss_search_is_still(world: &mut WebWorld, search: String) {
    tokio::time::sleep(Duration::from_millis(500)).await;
    let url = url::Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(search_of(&url), search);
}

#[then(expr = "the text to look up is {string}")]
async fn the_text_to_look_up_is(world: &mut WebWorld, entered: String) {
    holds(&text(world), &entered).await;
}

// Layout -----------------------------------------------------------------------------------------

fn show(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing button[type=submit]")
}

/// The severity's box and `other`'s, once both are drawn.
async fn boxes(world: &WebWorld, other: &Locator) -> Result<(BoundingBox, BoundingBox), String> {
    match (box_soon(&severity(world)).await?, box_soon(other).await?) {
        (Some(chosen), Some(found)) => Ok((chosen, found)),
        _ => Err("Not drawn.".to_owned()),
    }
}

// Two things are in one row where their vertical extents overlap, which holds however the row is
// aligned, whereas comparing their tops would not.
async fn same_row_as_severity(world: &WebWorld, other: &Locator) {
    retried(|| async move {
        let (chosen, found) = boxes(world, other).await?;
        if found.y < chosen.y + chosen.height && chosen.y < found.y + found.height {
            Ok(())
        } else {
            Err("Not in the severity's row.".to_owned())
        }
    })
    .await;
}

#[then("the text box is in the severity's row")]
async fn the_text_box_is_in_the_severitys_row(world: &mut WebWorld) {
    same_row_as_severity(world, &text(world)).await;
}

#[then("the Show button is in the severity's row")]
async fn the_show_button_is_in_the_severitys_row(world: &mut WebWorld) {
    same_row_as_severity(world, &show(world)).await;
}

#[then("the Show button is below the severity")]
async fn the_show_button_is_below_the_severity(world: &mut WebWorld) {
    let world = &*world;
    let other = show(world);
    let other = &other;
    retried(|| async move {
        let (chosen, found) = boxes(world, other).await?;
        if found.y >= chosen.y + chosen.height {
            Ok(())
        } else {
            Err("Not below.".to_owned())
        }
    })
    .await;
}

/// How many lines of text the first entry's row is, as many times as tall as its severity, which
/// is one line, as the nearest whole number: the little space between entries is less than half a
/// line.
async fn first_entry_lines(world: &WebWorld) -> Result<f64, String> {
    let entry = first(world);
    let (row, severity) = (
        box_soon(&entry.locator("summary")).await?,
        box_soon(&entry.locator(".log-entry-severity")).await?,
    );
    match (row, severity) {
        (Some(row), Some(severity)) if severity.height > 0.0 => {
            Ok((row.height / severity.height).round())
        }
        _ => Err("Not drawn.".to_owned()),
    }
}

async fn first_entry_is_lines_tall(world: &WebWorld, expected: f64) {
    retried(|| async move {
        let lines = first_entry_lines(world).await?;
        if (lines - expected).abs() < f64::EPSILON {
            Ok(())
        } else {
            Err(format!("The first entry is {lines} lines tall."))
        }
    })
    .await;
}

#[then("the first entry is one line tall")]
async fn the_first_entry_is_one_line_tall(world: &mut WebWorld) {
    first_entry_is_lines_tall(world, 1.0).await;
}

#[then("the first entry is two lines tall")]
async fn the_first_entry_is_two_lines_tall(world: &mut WebWorld) {
    first_entry_is_lines_tall(world, 2.0).await;
}

#[then("the first entry's message is below its severity")]
async fn the_first_entrys_message_is_below_its_severity(world: &mut WebWorld) {
    let entry = first(world);
    let (severity, message) = (
        entry.locator(".log-entry-severity"),
        entry.locator(".log-entry-message"),
    );
    let (severity, message) = (&severity, &message);
    retried(|| async move {
        match (box_soon(severity).await?, box_soon(message).await?) {
            (Some(severity), Some(message)) if message.y >= severity.y + severity.height - 1.0 => {
                Ok(())
            }
            (Some(_), Some(_)) => Err("Not below.".to_owned()),
            _ => Err("Not drawn.".to_owned()),
        }
    })
    .await;
}

/// The columns of `entry`, the request's id by its link, which is what is drawn.
fn columns_of(entry: &Locator) -> [Locator; 4] {
    [
        entry.locator(".log-entry-severity"),
        entry.locator("time.log-entry-written"),
        entry.locator(".log-entry-request a"),
        entry.locator(".log-entry-message"),
    ]
}

/// Checks that the first entry's columns are drawn in one font, at one size and weight, as the
/// browser works them out.
#[then("the first entry's columns are all in the same font, size and weight")]
async fn the_first_entrys_columns_are_alike(world: &mut WebWorld) {
    let columns = columns_of(&first(world));
    let columns = &columns;
    retried(|| async move {
        let mut looks = Vec::new();
        for column in columns {
            attached_within(column, 100.0).await?;
            looks.push(said(
                column
                    .evaluate::<String>(
                        "(found) => { const style = getComputedStyle(found); \
                         return `${style.fontFamily} ${style.fontSize} ${style.fontWeight}`; }",
                        (),
                    )
                    .await,
            )?);
        }
        if looks.iter().all(|look| *look == looks[0]) {
            Ok(())
        } else {
            Err(format!("The columns are drawn as {looks:?}."))
        }
    })
    .await;
}

// Colours ----------------------------------------------------------------------------------------

/// The colour the browser draws the words of `found` in.
async fn colour_of(found: &Locator) -> Result<String, String> {
    attached_within(found, 100.0).await?;
    said(
        found
            .evaluate::<String>("(found) => getComputedStyle(found).color", ())
            .await,
    )
}

// By what the entry says and not as the first: at Trace the site's own line for the page's request
// can come before it.
#[then(expr = "the columns of the entry {string} are all in the colour {string}")]
async fn the_entrys_columns_are_in_the_colour(
    world: &mut WebWorld,
    words: String,
    expected: String,
) {
    let columns = columns_of(&entry_saying(world, &words).first());
    let (columns, expected) = (&columns, &expected);
    retried(|| async move {
        let mut colours = Vec::new();
        for column in columns {
            colours.push(colour_of(column).await?);
        }
        if colours.iter().all(|colour| colour == expected) {
            Ok(())
        } else {
            Err(format!("The columns are in {colours:?}."))
        }
    })
    .await;
}

#[then(expr = "the first entry's details are in the colour {string}")]
async fn the_first_entrys_details_are_in_the_colour(world: &mut WebWorld, expected: String) {
    let details = first(world).locator(".log-entry-details");
    let (details, expected) = (&details, &expected);
    retried(|| async move {
        if !said(details.is_visible().await)? {
            return Err("The details are hidden.".to_owned());
        }
        let colour = colour_of(details).await?;
        if colour == *expected {
            Ok(())
        } else {
            Err(format!("The details are in {colour}."))
        }
    })
    .await;
}

#[then("the first entry's request's id is underlined")]
async fn the_first_entrys_request_is_underlined(world: &mut WebWorld) {
    let found = first(world).locator(".log-entry-request a");
    let found = &found;
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let line = said(
            found
                .evaluate::<String>("(found) => getComputedStyle(found).textDecorationLine", ())
                .await,
        )?;
        if line == "underline" {
            Ok(())
        } else {
            Err(format!("The request's id is drawn with the line {line:?}."))
        }
    })
    .await;
}

// Pages ------------------------------------------------------------------------------------------

// A Given too, for a scenario that changes how the log is read once the page has read it.
#[given(expr = "the page shows {int} entries")]
#[then(expr = "the page shows {int} entries")]
async fn the_page_shows_so_many_entries(world: &mut WebWorld, count: usize) {
    let found = entries(world);
    let found = &found;
    retried(|| async move {
        let shown = said(found.count().await)?;
        if shown == count {
            Ok(())
        } else {
            Err(format!("The page shows {shown} entries."))
        }
    })
    .await;
}

/// The link to the older, newer or newest entries, as the step names it.
fn page_link(world: &WebWorld, which: &str) -> Locator {
    let class = match which {
        "older" => "log-older",
        "newer" => "log-newer",
        "the newest" => "log-newest",
        other => panic!("There is no link to {other} entries."),
    };
    world
        .page()
        .locator(format!("main nav.log-pages a.{class}"))
}

#[then(regex = r"^the page has (a|no) link to (older|newer|the newest) entries$")]
async fn the_page_has_a_link(world: &mut WebWorld, has: String, which: String) {
    answered(world).await;
    let found = page_link(world, &which);
    let (found, expected, which) = (&found, usize::from(has == "a"), &which);
    retried(|| async move {
        let count = said(found.count().await)?;
        if count == expected {
            Ok(())
        } else {
            Err(format!("The page has {count} links to {which} entries."))
        }
    })
    .await;
}

// The admin opens the link in place and asks for the entries again, so the step waits until the
// page that had the link has gone, its link with it: the next page's links start from other
// entries.
#[given(regex = r"^the link to (older|newer) entries has been pressed$")]
#[when(regex = r"^the link to (older|newer) entries is pressed$")]
async fn the_link_is_pressed(world: &mut WebWorld, which: String) {
    let found = page_link(world, &which);
    let found = &found;
    retried(|| async move { attached_within(found, 100.0).await }).await;
    let href = found
        .get_attribute("href")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("The link to {which} entries goes nowhere."));
    found.click(None).await.unwrap_or_else(|failure| {
        panic!("The link to {which} entries could not be pressed: {failure}")
    });
    let gone = world
        .page()
        .locator(format!("main nav.log-pages a[href={}]", json!(href)));
    let gone = &gone;
    retried(|| async move {
        if said(gone.count().await)? == 0 {
            Ok(())
        } else {
            Err("The page has not moved.".to_owned())
        }
    })
    .await;
    // A log that is slow is not answered until the scenario says so, which is after this step.
    if world.kept::<SlowLog>().is_none() {
        answered(world).await;
    }
}

#[then(expr = "the link to the newest entries goes to {string}")]
async fn the_link_to_the_newest_goes_to(world: &mut WebWorld, address: String) {
    let found = page_link(world, "the newest");
    let (found, address) = (&found, &address);
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.get_attribute("href").await)?;
        if read.as_deref() == Some(address.as_str()) {
            Ok(())
        } else {
            Err(format!("The link to the newest entries goes to {read:?}."))
        }
    })
    .await;
}

#[then(regex = r"^the link to (older|newer) entries is in the test locale$")]
async fn the_link_is_in_the_test_locale(world: &mut WebWorld, which: String) {
    let found = page_link(world, &which);
    let found = &found;
    retried(|| async move {
        let shown = text_soon(found).await?;
        if is_marked(&shown) {
            Ok(())
        } else {
            Err(format!("The link says {shown:?}."))
        }
    })
    .await;
}

// Pruning ----------------------------------------------------------------------------------------

// Any button that says Prune, wherever it is on the page and whatever it is called, since what is
// held is that there is no way to prune at all.
#[then("the page has no Prune button")]
async fn the_page_has_no_prune_button(world: &mut WebWorld) {
    answered(world).await;
    let count = world
        .page()
        .locator("main button")
        .filter(FilterOptions::default().has_text("Prune"))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page has a Prune button.");
}
