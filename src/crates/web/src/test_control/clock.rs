//! The clock the test control sets: a scenario says what time it is, and puts it back.

use axum::response::IntoResponse;
use std::sync::{Arc, Mutex};

use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use super::answering::{body_of, refused};
use crate::requests::requested_at::Clock;

/// The time a site with the test control believes it is, which a call to the control can set.
///
/// Held as a distance from the clock beneath it, the machine's, so that the time goes on moving
/// after it has been set, as a clock does, rather than standing still. Clones share the one
/// distance, so the control that sets it and the site that reads it agree.
#[derive(Clone)]
pub struct SettableClock {
    beneath: Clock,
    distance: Arc<Mutex<SignedDuration>>,
}

impl std::fmt::Debug for SettableClock {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettableClock")
            .field("distance", &self.distance())
            .finish_non_exhaustive()
    }
}

impl SettableClock {
    /// A clock reading what `beneath` reads, until it is set.
    #[must_use]
    pub fn over(beneath: Clock) -> Self {
        Self {
            beneath,
            distance: Arc::new(Mutex::new(SignedDuration::ZERO)),
        }
    }

    /// The clock the site is served with, which reads whatever this has been set to as it is read.
    #[must_use]
    pub fn clock(&self) -> Clock {
        let beneath = Arc::clone(&self.beneath);
        let distance = Arc::clone(&self.distance);
        Arc::new(move || {
            let distance = *distance
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            beneath().saturating_add(distance)
        })
    }

    /// How far, in milliseconds, this has been set ahead of the clock beneath it, as it is when
    /// asked, and nothing where it has been set behind it. A clock set behind stamps nothing later
    /// than now, and the control stamps what has to be good by the machine's clock, as an account
    /// it makes is (`by_the_machine`), which is ahead of the site's then: taking the distance as it
    /// was would have refused every account made once a scenario had set the time back, as
    /// the home page's features (`lists/home/`) do in every one of their scenarios.
    #[must_use]
    pub fn set_ahead(&self) -> Arc<dyn Fn() -> i64 + Send + Sync> {
        let distance = Arc::clone(&self.distance);
        Arc::new(move || {
            let distance = *distance
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // Held at the end it overflows past, so that a clock set too far back for the count is
            // not read as set too far ahead.
            let millis = distance.as_millis();
            i64::try_from(millis).unwrap_or(if millis < 0 { i64::MIN } else { i64::MAX })
        })
    }

    /// Sets the time to `moment`, from which it goes on.
    pub fn set(&self, moment: Timestamp) {
        let distance = moment.duration_since(self.beneath().timestamp());
        *self.lock() = distance;
    }

    /// Puts the time back to the one beneath it.
    pub fn reset(&self) {
        *self.lock() = SignedDuration::ZERO;
    }

    fn beneath(&self) -> jiff::ZonedDateTime {
        (self.beneath)()
    }

    fn distance(&self) -> SignedDuration {
        *self.lock()
    }

    // A lock poisoned by a panic elsewhere still holds a whole distance, since writing one cannot
    // be stopped halfway, so it is read rather than passed on as a second panic.
    fn lock(&self) -> std::sync::MutexGuard<'_, SignedDuration> {
        self.distance
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

// The time the site believes it is: in UTC, to the millisecond.
pub(super) fn now(clock: &Clock) -> Response {
    let now = clock()
        .timestamp()
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "now": now }).to_string(),
    )
        .into_response()
}

// Sets the time to the moment the body names, as `{"now": "2031-03-04T05:06:07Z"}`.
//
// A body that names no moment, or that is not one the site can read, is refused as having none. So
// is a body not said to be JSON, or too large to be read: either way the call is refused and the
// clock is not moved. What is taken as a moment is an instant written with its offset, which every
// moment the specs set is. That a time that is not one, such as "yesterday", is refused is the
// clock's own rule's to say, and it says it.
pub(super) async fn set_the_clock(clock: SettableClock, request: Request) -> Response {
    let said = body_of(request).await;
    let Some(Value::String(moment)) = said.as_ref().and_then(|said| said.get("now")) else {
        return refused("TestControl.NowMissing");
    };
    let Ok(moment) = moment.parse::<Timestamp>() else {
        return refused("TestControl.NowNotAMoment");
    };
    clock.set(moment);
    StatusCode::NO_CONTENT.into_response()
}

// Puts the time back to the machine's, from which it goes on, and answers with nothing. Nothing
// else is put back, as forgetting what the site kept puts it back with the rest.
pub(super) fn put_the_clock_back(clock: &SettableClock) -> Response {
    clock.reset();
    StatusCode::NO_CONTENT.into_response()
}
