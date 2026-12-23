//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: waiting for what
//! was sent to be answered, and pressing what a page offers.

use crate::support::on_pages::pages::wait_for_address;
use crate::support::world::WebWorld;
use cucumber::{given, when};
use playwright_rs::{Locator, Page, Request};
use regex::Regex;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;

use super::the_list::loaded;
use super::years_and_sizes::list_offers;
use super::{path_of, settled};

/// The status of the first answer to a request the page sends that `sends` picks out, by its path
/// and its method, once it is in.
pub struct Answer(oneshot::Receiver<u16>);

impl Answer {
    /// The status the request was answered with, or 0 where it was answered with nothing.
    ///
    /// # Panics
    ///
    /// Where no such request is answered within half a minute, as long as Playwright waits for
    /// one.
    pub async fn status(self) -> u16 {
        tokio::time::timeout(Duration::from_secs(30), self.0)
            .await
            .expect("The request waited for was never answered.")
            .expect("The page was watched until it was answered.")
    }
}

/// Watches the page for the first request `sends` picks out by its path and its method, and the
/// answer to it, as Playwright's `waitForResponse` does with a function. Watched for before what
/// sends it is done, so that it cannot be missed.
///
/// Playwright for Rust waits for no response by a test of it, and its response event does not say
/// what request it answered, so the request is watched for as it is sent and then asked after
/// until its answer has come. Not as it finishes: a request answered with nothing to read, as an
/// add answered 201 is, was never said to have finished.
///
/// # Panics
///
/// Where the page cannot be watched.
pub async fn answer_to(
    page: &Page,
    sends: impl Fn(&str, &str) -> bool + Send + Sync + 'static,
) -> Answer {
    let (tell, told) = oneshot::channel::<u16>();
    let tell = Arc::new(Mutex::new(Some(tell)));
    let sends = Arc::new(sends);
    page.on_request(move |request: Request| {
        let tell = tell.clone();
        let sends = sends.clone();
        async move {
            if !sends(&path_of(&request.url()), &request.method()) {
                return Ok(());
            }
            let Some(tell) = tell.lock().expect("who to tell").take() else {
                return Ok(());
            };
            // Asked after apart from the watching, which every request the page sends waits on.
            tokio::spawn(async move {
                let status = loop {
                    if let Some(response) = request.existing_response() {
                        break response.status();
                    }
                    if request.failure().is_some() {
                        break 0;
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                };
                let _ = tell.send(status);
            });
            Ok(())
        }
    })
    .await
    .expect("the page watched");
    Answer(told)
}

// A competition's Players tab adds the player chosen in its drop-down with a button of its own
// rather than a form's, and sends nothing when nobody is chosen, as the tab does. Waited on like a
// form's, since a step that opened the page again before the add was answered would find nobody
// added: a scenario lost that race under the whole suite, and not on its own.
async fn adds_what_is_chosen(page: &Page, pressing: &Locator) -> bool {
    pressing
        .and_(&page.locator(".listed-adding button"))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("What is pressed could not be counted: {failure}"))
        == 1
        && !page
            .locator(".listed-adding .listed-choice")
            .input_value(None)
            .await
            .unwrap_or_else(|failure| panic!("The drop-down could not be read: {failure}"))
            .is_empty()
}

async fn waited_for(found: Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what}: {failure}"));
}

// Pressed, and waited on until what it does is done: a link followed, or a form's answer come back
// and acted on, so that the next step reads what pressing it did rather than the page as it was
// before.
#[given(expr = "{string} is pressed")]
#[when(expr = "{string} is pressed")]
async fn is_pressed(world: &mut WebWorld, option: String) {
    settled(world).await;
    let page = world.page();
    let from = path_of(&page.url());
    // What a form's button sends, where the page is one: creating a tournament from the new
    // tournament page, and changing one from its edit page.
    let answered = if from == "/admin/tournaments/new" {
        Some(
            answer_to(page, |to, method| {
                to == "/api/v1/tournaments" && method == "POST"
            })
            .await,
        )
    } else if from.ends_with("/edit") {
        Some(
            answer_to(page, |to, method| {
                to.starts_with("/api/v1/tournaments/") && method == "PATCH"
            })
            .await,
        )
    } else {
        None
    };
    // What a tab's form sends, on a tournament's page, which stays where it is and says what it
    // made of the answer: waited on until it has, so that the next step does not type into a form
    // still waiting to be told.
    let pressing = list_offers(world, &option);
    // A tab's form, or a modal dialog's form, which each stay where they are.
    let sends_a_tabs_form = pressing
        .and_(&page.locator(
            r#"form.tab-form button[type="submit"], dialog[open] form button[type="submit"]"#,
        ))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("What is pressed could not be counted: {failure}"))
        == 1
        || adds_what_is_chosen(page, &pressing).await;
    let sent_from_a_tab = if sends_a_tabs_form {
        // Where a tab's or dialog's form sends, which is /api/v1 for the routes that have moved
        // there and /api/site for those that have not.
        let sent_to = Regex::new(r"^/api/(?:site|v1)/tournaments/").expect("the pattern");
        Some(
            answer_to(page, move |to, method| {
                ["POST", "PUT"].contains(&method) && sent_to.is_match(to)
            })
            .await,
        )
    } else {
        None
    };
    pressing
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed: {failure}"));
    if let Some(sent) = sent_from_a_tab {
        sent.status().await;
        // Once the form has made what it will of the answer: a dialog says it is no longer busy,
        // or has closed.
        waited_for(
            page.locator(r#"dialog[open] form[aria-busy="false"], body:not(:has(dialog[open]))"#)
                .first(),
            "The dialog never settled",
        )
        .await;
        waited_for(
            page.locator(r#":is(#tab-panel, #page-list) section[aria-busy="false"]"#),
            "The tab never settled",
        )
        .await;
    }
    if let Some(answered) = answered {
        if (200..300).contains(&answered.status().await) {
            wait_for_address(page, |url| url.path() != from).await;
        } else {
            waited_for(
                page.locator(r#"form[aria-busy="false"]"#),
                "The form never settled",
            )
            .await;
        }
    }
    loaded(world).await;
}
