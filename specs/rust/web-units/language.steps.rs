//! The steps of `language.feature`, carried out in a browser against
//! `rust/crates/web/src/language.rs`, by way of the example form `form.feature` is carried out
//! against and the two example pages that fail beside it, served on a socket of their own. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
//!
//! The files of the support are included under names no steps beneath the web tier say of their
//! own, since the check that nothing beneath names the web tier (`layers.feature`) counts every
//! module a runner of the web tier's has as the web tier's, wherever its file is.
#![warn(clippy::pedantic)]
#[path = "support/browser.rs"]
#[allow(dead_code)]
mod browser;
#[path = "support/dialog_fields.rs"]
#[allow(dead_code)]
mod dialog_fields;
#[path = "support/example_failures.rs"]
mod example_failures;
#[path = "support/example_form.rs"]
#[allow(dead_code)]
mod example_form;
// The example range is the application's own, so that the example form's start, end and step
// break the rules they break in the validator's features.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "support/marks.rs"]
mod marks;
#[path = "support/languages.rs"]
#[allow(dead_code)]
mod scenario_languages;
#[path = "support/reader.rs"]
#[allow(dead_code)]
mod scenario_reader;

use std::collections::HashMap;

use browser::Browsing;
use cucumber::{World as _, given, then, when};
use example_failures::{EXAMPLE_FAILED_PATH, EXAMPLE_REFUSED_PATH};
use example_form::example_site;
use marks::unmarked_within;
use scenario_languages::{ENGLISH_FOR_SCENARIOS, unmarked};

/// What the browser says its reader reads, on every request from here on. The browser's own is
/// replaced rather than added to, so the scenario says all of it.
///
/// # Panics
///
/// Where the browser cannot be told what to ask for.
#[given(expr = "a browser that asks for {string}")]
async fn a_browser_that_asks_for(browsing: &mut Browsing, asked: String) {
    browsing
        .page
        .set_extra_http_headers(HashMap::from([("accept-language".to_owned(), asked)]))
        .await
        .expect("what the browser asks for set");
}

/// Checks that every word in the dialog came from the test locale's catalogue.
///
/// # Panics
///
/// Where a word in the dialog did not, or there is no dialog or no words in it, or the page cannot
/// be asked.
#[then("every word in the dialog is in the test locale")]
async fn every_word_in_the_dialog_is_in_the_test_locale(browsing: &mut Browsing) {
    let stray = unmarked_within(browsing, "section.dialog").await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

/// Checks that every word in the page's content came from the test locale's catalogue.
///
/// # Panics
///
/// Where a word in the content did not, or there is no content or no words in it, or the page
/// cannot be asked.
#[then("every word in the page's content is in the test locale")]
async fn every_word_in_the_pages_content_is_in_the_test_locale(browsing: &mut Browsing) {
    let stray = unmarked_within(browsing, "main").await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}"
    );
}

/// Opens the example page whose request breaks a rule.
///
/// # Panics
///
/// As `Browsing::open` does: where the page could not be opened.
#[when("a page whose request breaks a rule is opened")]
async fn a_page_whose_request_breaks_a_rule_is_opened(browsing: &mut Browsing) {
    browsing.open(EXAMPLE_REFUSED_PATH).await;
}

/// Opens the example page that fails.
///
/// # Panics
///
/// As `Browsing::open` does: where the page could not be opened.
#[when("a page that fails is opened")]
async fn a_page_that_fails_is_opened(browsing: &mut Browsing) {
    browsing.open(EXAMPLE_FAILED_PATH).await;
}

/// Which of the pages the reader is on, by the words it is headed with. Read with the test locale's
/// marks taken off, and compared against English, so that the step says the same thing whatever
/// language the page is in: what it is here to tell apart is the pages, and whether the words came
/// from a catalogue is the step above.
///
/// # Panics
///
/// Where the page does not say the words for `key`, or English has no words for `key`, or the
/// page's content cannot be read.
#[then(expr = "the page says the words for {string}")]
async fn the_page_says_the_words_for(browsing: &mut Browsing, key: String) {
    let said = ENGLISH_FOR_SCENARIOS
        .words
        .get(&key)
        .unwrap_or_else(|| panic!("English has no words for {key}."));
    let shown = unmarked(
        &browsing
            .page
            .locator("main")
            .inner_text()
            .await
            .expect("the page's content read"),
    );
    assert!(shown.contains(said.as_str()), "The page says {shown:?}.");
}

#[tokio::main]
async fn main() {
    browser::serve(example_site()).await;
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Six at a time, as the
    // TypeScript scenarios are run, each in a context of its own, which is closed once its
    // scenario is over, whether it passed or not. The browser is stopped first, whatever the run
    // said: `main` returning with it open never ends, and exiting with it open leaves it running.
    let writer = Browsing::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(6)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(browsing) = world {
                    browsing.close().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/language.feature"
        ))
        .await;
    browser::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
