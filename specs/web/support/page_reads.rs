//! How a step reads the page: what Playwright for Rust answers, turned into what a step found
//! wrong or into a failure that says what could not be read. The TypeScript harness has no file
//! of these, since Playwright for TypeScript throws where it cannot read and waits before it
//! reads; the Rust steps each wrote the same few lines for both, and these are those lines once.
//!
//! A reader that panics takes the words it fails with from its caller, since the steps that share
//! it fail with words of their own, and a failure a scenario reports is not to change with where
//! the reader is kept.
use playwright_rs::Locator;
use playwright_rs::protocol::{BoundingBox, WaitForOptions, WaitForState};

/// What Playwright said went wrong, as what a check found wrong.
///
/// # Errors
///
/// Where Playwright failed, with what it said.
pub fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

/// A reading of the page, as what was found wrong where it cannot be read.
///
/// # Errors
///
/// Where it could not be read, with `what` could not be.
pub fn read<T>(result: playwright_rs::Result<T>, what: &str) -> Result<T, String> {
    result.map_err(|failure| format!("{what}: {failure}"))
}

/// Waits for `found` to be on the page, as Playwright for TypeScript waits before it measures an
/// element or runs something on it: Playwright for Rust does neither, and finds nothing where the
/// page has not drawn it yet.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting.
pub async fn attached(found: &Locator) {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("It is not on the page: {failure}"));
}

/// Waits for `found` to be drawn.
///
/// # Panics
///
/// Where it is not drawn before Playwright stops waiting, with `what` is not.
pub async fn drawn(found: &Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not drawn: {failure}"));
}

/// Waits `milliseconds` at most for `found` to be on the page, as the TypeScript steps wait when
/// they read with a `timeout` of their own, so that what is not drawn yet is asked about again by
/// a retry rather than waited out by Playwright.
///
/// # Errors
///
/// Where it is not on the page in that time.
pub async fn attached_within(found: &Locator, milliseconds: f64) -> Result<(), String> {
    read(
        found
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(milliseconds)
                    .build(),
            )
            .await,
        "It is not on the page",
    )
}

/// The attribute `name` of `found`, once it is on the page ([`attached_within`]).
///
/// # Errors
///
/// Where `found` is not on the page in `milliseconds`, or cannot be read.
pub async fn attribute_within(
    found: &Locator,
    name: &str,
    milliseconds: f64,
) -> Result<Option<String>, String> {
    attached_within(found, milliseconds).await?;
    read(found.get_attribute(name).await, "It could not be read")
}

/// The words of `found` as the browser lays them out, once it is on the page
/// ([`attached_within`]).
///
/// # Errors
///
/// Where `found` is not on the page in `milliseconds`, or cannot be read.
pub async fn inner_text_within(found: &Locator, milliseconds: f64) -> Result<String, String> {
    attached_within(found, milliseconds).await?;
    read(found.inner_text().await, "It could not be read")
}

/// The `at`th of `found`, counted from nought, where a step counts in a `usize` and Playwright
/// in an `i32`.
///
/// # Panics
///
/// Where `at` is more than an `i32` holds, which nothing on a page is.
pub fn nth(found: &Locator, at: usize) -> Locator {
    found.nth(i32::try_from(at).expect("a small number"))
}

/// How many of `found` there are now.
///
/// # Panics
///
/// Where they cannot be counted, with `failing` and what Playwright said.
pub async fn count_of(found: &Locator, failing: &str) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("{failing}: {failure}"))
}

/// What `found` says, as a reader reads it, one space between each word.
///
/// # Panics
///
/// Where it cannot be read, with `failing` and what Playwright said.
pub async fn words_of(found: &Locator, failing: &str) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("{failing}: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The text of `found`, without the space around it, or nothing where it has none.
///
/// # Panics
///
/// Where it cannot be read, with `failing` and what Playwright said.
pub async fn trimmed_text_of(found: &Locator, failing: &str) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("{failing}: {failure}"))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The attribute `name` of `found`, or nothing where it has none.
///
/// # Panics
///
/// Where it cannot be read.
pub async fn attribute_of(found: &Locator, name: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("Its {name} could not be read: {failure}"))
}

/// Where `found` is drawn, or nothing where it is not laid out.
///
/// # Panics
///
/// Where it cannot be measured.
pub async fn bounding_box_of(found: &Locator) -> Option<BoundingBox> {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
}

/// Each of `texts` without the space around it.
pub fn trimmed(texts: Vec<String>) -> Vec<String> {
    texts
        .into_iter()
        .map(|each| each.trim().to_owned())
        .collect()
}
