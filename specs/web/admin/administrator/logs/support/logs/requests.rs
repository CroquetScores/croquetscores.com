//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: requests
//! whose lines are read.

use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use jiff::Timestamp;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use serde_json::{Value, json};

use crate::support::asking::http::client;
use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::on_pages::pages::wait_for_address;
use crate::support::on_pages::tournament_page::retried;
use crate::support::running::journal;
use crate::support::running::site::site;
use crate::support::world::WebWorld;

use super::narrowing::{search_of, text};
use super::{box_soon, iso, text_soon};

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

pub(super) fn entries(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main ul.log-entries > li > details.log-entry")
}

pub(super) fn first(world: &WebWorld) -> Locator {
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
pub(super) async fn answered(world: &WebWorld) {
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
pub(super) struct Pressed {
    pub(super) words: String,
    pub(super) address: String,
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
pub(super) fn entry_saying(world: &WebWorld, words: &str) -> Locator {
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

pub(super) fn says_none(world: &WebWorld) -> Locator {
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
