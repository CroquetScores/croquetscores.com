//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: the range.

use cucumber::{given, then, when};
use jiff::civil::DateTime;
use jiff::{SignedDuration, Timestamp};
use playwright_rs::Locator;

use crate::support::browsing::browser::with_scripting;
use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::locales::marks::is_marked;
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::layout::same_row_as_severity;
use super::narrowing::holds;
use super::text_soon;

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
