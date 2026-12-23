//! The steps of `security_txt.feature`: what the security file says, read from a plain request
//! (`support/on_pages/public_pages.rs`), as whoever finds a problem reads it.
use cucumber::{then, when};
use jiff::{SignedDuration, Timestamp};

use crate::support::on_pages::public_pages::{ask_for, page_asked};
use crate::support::world::WebWorld;

// The website the file is asked of; it says the same on each.
const THE_WEBSITE: &str = "croquetscores.com";

#[when("the security file is asked for")]
async fn the_security_file_is_asked_for(world: &mut WebWorld) {
    ask_for(world, "/.well-known/security.txt", THE_WEBSITE, None).await;
}

/// The values of every field of the file named `field`, which RFC 9116 writes as "Name: value",
/// a field to a line, and lets a name be written in any case.
fn values_of<'a>(world: &'a WebWorld, field: &str) -> Vec<&'a str> {
    page_asked(world)
        .body
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case(field))
        .map(|(_, value)| value.trim())
        .collect()
}

/// When the file says it expires.
///
/// # Panics
///
/// Where it does not say, says more than once, or says in a way that is not a time.
fn expires(world: &WebWorld) -> Timestamp {
    let said = values_of(world, "Expires");
    assert_eq!(said.len(), 1, "The file says it expires {said:?}.");
    said[0]
        .parse()
        .unwrap_or_else(|failure| panic!("{} is not a time: {failure}", said[0]))
}

#[then("the security file is found")]
async fn the_security_file_is_found(world: &mut WebWorld) {
    assert_eq!(page_asked(world).status, 200);
}

#[then("the security file is plain text")]
async fn the_security_file_is_plain_text(world: &mut WebWorld) {
    let kind = page_asked(world)
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(kind.starts_with("text/plain"), "It is {kind}.");
}

#[then(expr = "the security file says to report to {string}")]
async fn the_security_file_says_to_report_to(world: &mut WebWorld, contact: String) {
    let said = values_of(world, "Contact");
    assert!(said.contains(&contact.as_str()), "It says {said:?}.");
}

#[then(expr = "the security file's policy is {string}")]
async fn the_security_files_policy_is(world: &mut WebWorld, policy: String) {
    assert_eq!(values_of(world, "Policy"), [policy.as_str()]);
}

#[then(expr = "the security file's preferred language is {string}")]
async fn the_security_files_preferred_language_is(world: &mut WebWorld, language: String) {
    assert_eq!(values_of(world, "Preferred-Languages"), [language.as_str()]);
}

#[then("the security file says when it expires")]
async fn the_security_file_says_when_it_expires(world: &mut WebWorld) {
    expires(world);
}

#[then(expr = "the security file expires more than {int} days from now")]
async fn the_security_file_expires_more_than_days_from_now(world: &mut WebWorld, days: i64) {
    let expires = expires(world);
    let soonest = Timestamp::now() + SignedDuration::from_hours(days * 24);
    assert!(
        expires > soonest,
        "The file expires {expires}: move the date in security_txt.rs on, to less than a year away."
    );
}

#[then("the security file expires within a year from now")]
async fn the_security_file_expires_within_a_year_from_now(world: &mut WebWorld) {
    let expires = expires(world);
    let latest = Timestamp::now() + SignedDuration::from_hours(365 * 24);
    assert!(expires <= latest, "The file expires {expires}.");
}
