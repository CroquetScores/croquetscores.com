//! The page where an administrator sees and sets database access (`database_status.feature`), in
//! a real browser, and the answers it asks of the site. That access is on or off, and what readers
//! are told, are said in `file_database_access.steps.rs`, which does it of the site the scenario
//! is about where it has no file of its own. The TypeScript is
//! `specs/web/admin/administrator/database-status/databaseStatus.steps.ts`.
use std::collections::HashMap;

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FetchOptions;
use serde_json::json;

use crate::support::modal_dialog::pattern_in_selector;
use crate::support::tournament_page::retried;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

// The words of a button are given by the scenario as a pattern, as the TypeScript writes them
// into its `RegExp` as they are: none of the buttons' words has anything a pattern reads.
fn button_called(world: &WebWorld, words: &str) -> Locator {
    world.page().locator(format!(
        "main button >> internal:has-text={}",
        pattern_in_selector(&format!("^{words}$"))
    ))
}

fn status(world: &WebWorld) -> Locator {
    world.page().locator("main [data-access]")
}

/// What Playwright said went wrong, as what a check found wrong.
fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

/// Checks again and again that the attribute `name` of `found` is `expected`.
///
/// # Panics
///
/// Where it never is.
async fn attribute_comes_to_be(found: &Locator, name: &str, expected: &str) {
    retried(|| async {
        let read = said(found.get_attribute(name).await)?;
        if read.as_deref() == Some(expected) {
            Ok(())
        } else {
            Err(format!("Its {name} is {read:?}, and not {expected:?}."))
        }
    })
    .await;
}

#[then(regex = r"^the page says database access is (on|off)$")]
async fn the_page_says_database_access_is(world: &mut WebWorld, which: String) {
    attribute_comes_to_be(&status(world), "data-access", &which).await;
}

#[then(expr = "the page says {int} minutes are expected")]
async fn the_page_says_minutes_are_expected(world: &mut WebWorld, minutes: u32) {
    let expected = world.page().locator("main [data-expected]");
    attribute_comes_to_be(&expected, "data-expected", &minutes.to_string()).await;
}

#[then(expr = "the page says readers are told {string}")]
async fn the_page_says_readers_are_told(world: &mut WebWorld, words: String) {
    let told = world.page().locator(r#"main [data-told="words"]"#);
    retried(|| async {
        let read = said(told.inner_text().await)?;
        if read.contains(&words) {
            Ok(())
        } else {
            Err(format!("Readers are told {read:?}."))
        }
    })
    .await;
}

#[then("the page says readers are told the usual sentence")]
async fn the_page_says_readers_are_told_the_usual_sentence(world: &mut WebWorld) {
    let told = world.page().locator("main [data-told]");
    attribute_comes_to_be(&told, "data-told", "usual").await;
}

// What a reader who is let through to nothing else is shown.
#[then("the maintenance page is shown")]
async fn the_maintenance_page_is_shown(world: &mut WebWorld) {
    let usual = words_for("errors.maintenance");
    let body = world.page().locator("body");
    retried(|| async {
        let read = said(body.inner_text().await)?;
        if read.contains(usual) {
            Ok(())
        } else {
            Err(format!("The page says {read:?}."))
        }
    })
    .await;
}

// The form ---------------------------------------------------------------------------------------

#[given(expr = "{string} is typed in the minutes field")]
async fn is_typed_in_the_minutes_field(world: &mut WebWorld, minutes: String) {
    world
        .page()
        .locator("#field-minutes")
        .fill(&minutes, None)
        .await
        .unwrap_or_else(|failure| panic!("The minutes could not be typed: {failure}"));
}

#[given(expr = "{string} is typed in the words field")]
async fn is_typed_in_the_words_field(world: &mut WebWorld, words: String) {
    world
        .page()
        .locator("#field-words")
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("The words could not be typed: {failure}"));
}

#[given(regex = r"^(Turn off|Change|Turn on) is pressed$")]
#[when(regex = r"^(Turn off|Change|Turn on) is pressed$")]
async fn is_pressed(world: &mut WebWorld, button: String) {
    button_called(world, &button)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
}

#[then(regex = r"^(Turn on|Change) is not offered$")]
async fn is_not_offered(world: &mut WebWorld, button: String) {
    // Once the page has drawn the form, which Turn off is always in.
    button_called(world, "Turn off")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page has drawn no form: {failure}"));
    let count = button_called(world, &button)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The buttons could not be counted: {failure}"));
    assert_eq!(count, 0, "{button} is offered.");
}

#[then("the minutes field says the minutes are needed")]
async fn the_minutes_field_says_the_minutes_are_needed(world: &mut WebWorld) {
    let message = world.page().locator("#field-minutes-message");
    attribute_comes_to_be(&message, "data-refused", "DatabaseAccess.MinutesNeeded").await;
}

#[then(expr = "the minutes field is refused as {string}")]
async fn the_minutes_field_is_refused_as(world: &mut WebWorld, code: String) {
    let message = world.page().locator("#field-minutes-message");
    attribute_comes_to_be(&message, "data-refused", &code).await;
}

// The answers the page asks of the site ----------------------------------------------------------

/// The status the site last answered the scenario's own request with.
struct Answered(u16);

/// What the scenario's browser sends with every request, with the type of what it sends where it
/// sends something.
fn headers_of(world: &WebWorld, sending: bool) -> HashMap<String, String> {
    let mut headers = world.extra_headers.clone();
    if sending {
        headers.insert("content-type".to_owned(), "application/json".to_owned());
    }
    headers
}

// As the signed-in reader's browser would ask, with its cookies: the browser's own way of asking,
// which shares them.
#[when("the database access status is asked for")]
async fn the_database_access_status_is_asked_for(world: &mut WebWorld) {
    let request = world
        .context()
        .request()
        .await
        .unwrap_or_else(|failure| panic!("The browser cannot ask: {failure}"));
    let response = request
        .get(
            &format!("{}/api/site/database-access", world.base_url),
            FetchOptions::builder()
                .headers(headers_of(world, false))
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The site did not answer: {failure}"));
    world.keep(Answered(response.status()));
}

#[when(expr = "database access is asked to be turned off for {int} minutes")]
async fn database_access_is_asked_to_be_turned_off_for_minutes(
    world: &mut WebWorld,
    minutes: u32,
) {
    let request = world
        .context()
        .request()
        .await
        .unwrap_or_else(|failure| panic!("The browser cannot ask: {failure}"));
    let response = request
        .post(
            &format!("{}/api/site/database-access/off", world.base_url),
            FetchOptions::builder()
                .headers(headers_of(world, true))
                .post_data(json!({ "minutes": minutes, "words": "" }).to_string())
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The site did not answer: {failure}"));
    world.keep(Answered(response.status()));
}

#[then("the answer is refused")]
async fn the_answer_is_refused(world: &mut WebWorld) {
    let status = world.kept::<Answered>().map(|Answered(status)| *status);
    assert!(
        matches!(status, Some(401 | 422)),
        "The answer was {status:?}, not a refusal."
    );
}
