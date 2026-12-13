//! The page where an administrator reads the server's log (`logs.feature`), in a real browser. The
//! entries are filled in once the API has answered, so every step waits for what it looks at. The
//! TypeScript is `specs/web/admin/administrator/logs/logs.steps.ts`.
use cucumber::{given, then, when};
use jiff::{SignedDuration, Timestamp};
use playwright_rs::protocol::{FilterOptions, WaitForOptions, WaitForState};
use playwright_rs::{BoundingBox, Locator, WaitUntil};
use serde_json::{Map, Value};

use crate::support::control::{Method, call, site_now};
use crate::support::pages::wait_for_address;
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

/// How long ago each of the moments a scenario names was, in seconds.
fn seconds_ago(ago: &str) -> i64 {
    match ago {
        "a minute ago" => 60,
        "an hour and a minute ago" => 61 * 60,
        "two hours ago" => 2 * 60 * 60,
        _ => 0,
    }
}

/// A moment as JavaScript's `toISOString` writes it: to the millisecond, in UTC.
fn iso(moment: Timestamp) -> String {
    moment.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// What Playwright said went wrong, as what a check found wrong.
fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

// Waited for a tenth of a second, as the TypeScript reads with `{ timeout: 100 }`, so that what is
// not drawn yet is asked about again rather than waited out.
async fn soon(found: &Locator) -> Result<(), String> {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(100.0)
                .build(),
        )
        .await
        .map_err(|failure| format!("It is not on the page: {failure}"))
}

async fn text_soon(found: &Locator) -> Result<String, String> {
    soon(found).await?;
    said(found.inner_text().await)
}

async fn box_soon(found: &Locator) -> Result<Option<BoundingBox>, String> {
    soon(found).await?;
    said(found.bounding_box().await)
}

// An entry is written against the clock the site reads, which a scenario holds still, and not
// against the machine's, which the site never asks. A part the scenario leaves out arrives empty.
#[given(
    regex = r#"^the log has an entry "([^"]*)"(?: at the severity (\w+))?(?: written at "([^"]*)")?(?: with the reference "([^"]*)")?(?: written (a minute ago|an hour and a minute ago|two hours ago))?$"#
)]
async fn the_log_has_an_entry(
    _world: &mut WebWorld,
    message: String,
    severity: String,
    written_at: String,
    reference: String,
    ago: String,
) {
    let now = site_now().await;
    let when = if written_at.is_empty() {
        now - SignedDuration::from_secs(seconds_ago(&ago))
    } else {
        written_at
            .parse::<Timestamp>()
            .unwrap_or_else(|failure| panic!("\"{written_at}\" is not a moment: {failure}"))
    };
    let mut entry = Map::new();
    entry.insert("message".to_owned(), Value::String(message));
    // The page starts at Warn, so an entry whose severity a scenario does not name is Warn, or it
    // would be kept and then not shown.
    entry.insert(
        "severity".to_owned(),
        Value::String(if severity.is_empty() {
            "Warn".to_owned()
        } else {
            severity
        }),
    );
    entry.insert("writtenAt".to_owned(), Value::String(iso(when)));
    if !reference.is_empty() {
        entry.insert("reference".to_owned(), Value::String(reference));
    }
    let answer = call(Method::Post, "/log-entries", Some(Value::Object(entry))).await;
    assert_eq!(answer.status, 201, "{}", answer.body);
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
            Err(format!(
                "The entries say {messages:?}, and not {expected}."
            ))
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
    let expected = iso(
        moment
            .parse::<Timestamp>()
            .unwrap_or_else(|failure| panic!("\"{moment}\" is not a moment: {failure}")),
    );
    let found = entry_saying(world, &words)
        .first()
        .locator("time.log-entry-written");
    let (found, expected) = (&found, &expected);
    retried(|| async move {
        soon(found).await?;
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
// a reader's eye follows only as far as the layout lets it.
#[then("the first entry's severity comes before when it was written")]
async fn the_first_entrys_severity_comes_before_when_it_was_written(world: &mut WebWorld) {
    let severity = first(world).locator(".log-entry-severity");
    let written = first(world).locator("time.log-entry-written");
    let (severity, written) = (&severity, &written);
    retried(|| async move {
        let (Some(severity), Some(written)) = (box_soon(severity).await?, box_soon(written).await?)
        else {
            return Err("Not drawn.".to_owned());
        };
        if severity.x < written.x {
            Ok(())
        } else {
            Err("The severity is not first.".to_owned())
        }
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

// Looked for once an entry is drawn, which is when the page has answered, so that a page not yet
// drawn is not taken for one that does not say it.
#[then("the page does not say there are no log entries")]
async fn the_page_does_not_say_there_are_no_log_entries(world: &mut WebWorld) {
    one_entry_drawn(world).await;
    let count = says_none(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page says there are no log entries.");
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
        soon(found).await?;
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

#[then(expr = "the address's search is {string}")]
async fn the_addresss_search_is(world: &mut WebWorld, search: String) {
    wait_for_address(world.page(), |url| {
        url.query().map(|query| format!("?{query}")).unwrap_or_default() == search
    })
    .await;
}

#[then(expr = "the text to look up is {string}")]
async fn the_text_to_look_up_is(world: &mut WebWorld, entered: String) {
    holds(&text(world), &entered).await;
}

// Layout -----------------------------------------------------------------------------------------

fn prune(world: &WebWorld) -> Locator {
    world.page().locator("main button.log-prune")
}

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

#[then("the Prune button is in the severity's row")]
async fn the_prune_button_is_in_the_severitys_row(world: &mut WebWorld) {
    same_row_as_severity(world, &prune(world)).await;
}

#[then("the Prune button is below the severity")]
async fn the_prune_button_is_below_the_severity(world: &mut WebWorld) {
    let world = &*world;
    let other = prune(world);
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

// Pruning ----------------------------------------------------------------------------------------

fn dialog(world: &WebWorld) -> Locator {
    world.page().locator("dialog.modal-dialog[open]")
}

#[given("the Prune button is pressed")]
#[when("the Prune button is pressed")]
async fn the_prune_button_is_pressed(world: &mut WebWorld) {
    prune(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Prune could not be pressed: {failure}"));
}

#[then("the page asks whether to remove the log from before the last hour")]
async fn the_page_asks_whether_to_remove_the_log_from_before_the_last_hour(world: &mut WebWorld) {
    let asked = dialog(world);
    let asked = &asked;
    retried(|| async move {
        if said(asked.is_visible().await)? {
            Ok(())
        } else {
            Err("Nothing is asked.".to_owned())
        }
    })
    .await;
}

#[when("the pruning is declined")]
async fn the_pruning_is_declined(world: &mut WebWorld) {
    dialog(world)
        .locator("button:not(.button-submit)")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The pruning could not be declined: {failure}"));
}

#[when("the pruning is agreed to")]
async fn the_pruning_is_agreed_to(world: &mut WebWorld) {
    dialog(world)
        .locator("button.button-submit")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The pruning could not be agreed to: {failure}"));
}

#[then(regex = r"^the page says (\d+) entries were removed$")]
async fn the_page_says_entries_were_removed(world: &mut WebWorld, count: u64) {
    let removed = world.page().locator("main [data-removed]");
    let removed = &removed;
    retried(|| async move {
        soon(removed).await?;
        let read = said(removed.get_attribute("data-removed").await)?;
        if read.as_deref().and_then(|read| read.parse::<u64>().ok()) == Some(count) {
            Ok(())
        } else {
            Err(format!("The page says {read:?} entries were removed."))
        }
    })
    .await;
}
