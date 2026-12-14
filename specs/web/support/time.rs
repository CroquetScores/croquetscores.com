//! Time passing, as a scenario says it: the site's clock is put on by what is said, from wherever
//! it reads now, which for a scenario that has said nothing is the machine's. A link made before
//! is as old as it has been let to get. The TypeScript harness's was `specs/web/support/time.ts`.
use cucumber::given;
use jiff::SignedDuration;

use super::control::{set_the_clock, site_now};
use super::world::WebWorld;

const A_MINUTE: i64 = 60 * 1000;
const AN_HOUR: i64 = 60 * A_MINUTE;
const A_DAY: i64 = 24 * AN_HOUR;

/// Puts the site's clock on by `milliseconds` from wherever it reads now.
///
/// # Panics
///
/// Where the site will not set its clock, or the moment is past what a clock can read.
pub async fn passes(milliseconds: i64) {
    let now = site_now().await;
    let then = now
        .checked_add(SignedDuration::from_millis(milliseconds))
        .expect("a moment a clock can read");
    set_the_clock(&then.to_string()).await;
}

#[given("an hour and a minute have passed")]
async fn an_hour_and_a_minute_have_passed(_world: &mut WebWorld) {
    passes(AN_HOUR + A_MINUTE).await;
}

#[given(expr = "{int} hours and a minute have passed")]
async fn hours_and_a_minute_have_passed(_world: &mut WebWorld, hours: i64) {
    passes(hours * AN_HOUR + A_MINUTE).await;
}

#[given(expr = "{int} hours and {int} minutes have passed")]
async fn hours_and_minutes_have_passed(_world: &mut WebWorld, hours: i64, minutes: i64) {
    passes(hours * AN_HOUR + minutes * A_MINUTE).await;
}

#[given(expr = "{int} hours have passed")]
async fn hours_have_passed(_world: &mut WebWorld, hours: i64) {
    passes(hours * AN_HOUR).await;
}

#[given("a minute has passed")]
async fn a_minute_has_passed(_world: &mut WebWorld) {
    passes(A_MINUTE).await;
}

#[given(expr = "{int} minutes have passed")]
async fn minutes_have_passed(_world: &mut WebWorld, minutes: i64) {
    passes(minutes * A_MINUTE).await;
}

#[given(expr = "{int} days have passed")]
async fn days_have_passed(_world: &mut WebWorld, days: i64) {
    passes(days * A_DAY).await;
}
