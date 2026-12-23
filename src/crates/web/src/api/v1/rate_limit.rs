//! What every request under `/api/v1` is counted against (`rate_limit.feature`, and
//! `day_with_no_key.feature` for the day's allowance of a caller with no key).
//!
//! Two counts are made: a minute's and a day's. Every request counts the same, a list as much as a
//! read of one tournament: the allowance is the one set on the key, so that raising it for a
//! partner changes the key and nothing else, and a second, hidden allowance for lists would make
//! what the key says untrue. A request is let through only if both allow it, and the headers it is
//! answered with are those of the minute's. The minute's is counted first, so that a request it
//! refuses is not counted against the day, which a caller that keeps trying while it waits would
//! otherwise use up.
//!
//! Counted by the key where the request carries one that works, by the account of a reader signed
//! in where it carries none, and by the address otherwise, the last two with a smaller allowance: a
//! key that does not work is counted by address as well, since making keys up must not be a way to
//! an allowance. Counts are kept in this process by the machine's clock. A second process would
//! count for itself, which the issue that decided this (#684) accepts while there is one.
//!
//! Past 100,000 callers counted at once, the one whose count began first is forgotten and begins
//! again, as each of the site's other limits forgets one (assets.rs). Either way a caller pushed
//! out starts its count again. It is kept the same as the site's other limits since forgetting by
//! the moment a count began is what finds the counts that are over without looking at all of them.
//!
//! A reader signed in to the website who sends no key is let through uncounted where they change
//! something: the website's own pages at work, which `/api/site` was never counted for, so a route
//! moved here does not start being counted. An address there is nothing at is counted whoever asks.
//! The lists a form of the website chooses from are let through the same way ([`Asks::Choices`]),
//! since a form asks for them each time it is opened, as it asked `/api/site` before. So is what the
//! admin reads of what a reader looks after ([`Asks::Managed`]), which it asks for each time a page,
//! a tab or a note is opened, and which nobody else is answered; no other read is.
//!
//! What such a reader reads is counted by their account rather than by address, with the allowance
//! of a caller with no key (#1647). An app that works with each manager's own sign-in and has no
//! key of its own may run as a Worker on Cloudflare, whose address other Workers may share: counted
//! by address, every manager would share one allowance with each other and with programs that are
//! nothing to do with them. Letting the reads through uncounted, as the changes
//! are, was the other way it could have gone; it was not taken because a read is what a program
//! scanning the site does, and an account anybody can make would then be a way to read without
//! limit.

use std::fmt;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::api_keys::identify_api_key::{
    ApiKeyIdentified, IdentifyApiKey,
};

use crate::api::v1::api_key::key_of;
use crate::readers::reader::reader_of;
use crate::requests::trusted_proxy::{Believed, address_of};
use crate::serving::assets::Counts;
use crate::serving::errors::{Failed, WithStatus};

/// What a caller with no key may ask for in a minute.
pub const REQUESTS_A_MINUTE_WITH_NO_KEY: u32 = 10;

/// What a caller with no key may ask for in a day, unless a site that has the test control is told
/// less.
pub const REQUESTS_A_DAY_WITH_NO_KEY_USUALLY: u32 = 500;

const A_MINUTE: Duration = Duration::from_secs(60);
const A_DAY: Duration = Duration::from_hours(24);

// The headers the issue names, which say what the allowance was, what is left of it and when it is
// made again, and how long to wait once it is used.
const LIMIT: HeaderName = HeaderName::from_static("ratelimit-limit");
const REMAINING: HeaderName = HeaderName::from_static("ratelimit-remaining");
const RESET: HeaderName = HeaderName::from_static("ratelimit-reset");
const RETRY_AFTER: HeaderName = HeaderName::from_static("retry-after");

/// Who a request comes from: a key that works, or only an address.
#[derive(Debug, Clone)]
pub struct Caller {
    /// What the key it carries is, where it works.
    pub key: Option<ApiKeyIdentified>,
    /// Whether it carried a key at all, which may not work.
    pub carried_key: bool,
}

/// A request counted and let through: who it is from, and the headers every answer to it carries.
#[derive(Debug)]
pub struct Counted {
    /// Who the request is from.
    pub caller: Caller,
    /// What the count says of the allowance, which every answer to the request carries.
    pub headers: HeaderMap,
}

/// What a route asks of the site, which decides whether a reader signed in to the website is
/// counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asks {
    /// To read, or what answers an address there is nothing at, which any caller is counted for.
    Read,
    /// To change something.
    Change,
    /// To read one of the lists a form of the website chooses from: the sports, the formats or the
    /// countries, the names it suggests from, or whether Advantage Golf Croquet is offered.
    Choices,
    /// To read what the admin reads of what a reader looks after: the tournaments they manage or
    /// score and their years, or what only a tournament's managers are answered, its notes, one of
    /// them, its scorers, its teams and a team's players.
    Managed,
}

/// The counts of every caller, and what one with no key is allowed.
///
/// Its `Debug` writes out whose word it takes and what one with no key is allowed, and leaves out
/// the counts, which are every caller's address.
pub struct Allowances {
    believed: Option<Believed>,
    a_day_with_no_key: u64,
    minute: Mutex<Counts>,
    day: Mutex<Counts>,
}

impl fmt::Debug for Allowances {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Allowances")
            .field("believed", &self.believed)
            .field("a_day_with_no_key", &self.a_day_with_no_key)
            .finish_non_exhaustive()
    }
}

impl Allowances {
    /// Allowances for callers counted by the address `trusted_proxies` say a request is to be read
    /// as coming from (`requests/trusted_proxy.rs`), with `a_day_with_no_key` a day for one with no key.
    ///
    /// # Panics
    ///
    /// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
    /// site's settings refuses before anything is built.
    #[must_use]
    pub fn new(trusted_proxies: &[String], a_day_with_no_key: u64) -> Self {
        Self {
            believed: Believed::of(trusted_proxies),
            a_day_with_no_key,
            minute: Mutex::new(Counts::over(A_MINUTE)),
            day: Mutex::new(Counts::over(A_DAY)),
        }
    }
}

/// The request with `parts` counted against the allowances of whoever sent it, found first, so that
/// the counts and the route agree about who it is and the key is looked up once. One that
/// [`Asks::Change`], [`Asks::Choices`] or [`Asks::Managed`], from a reader signed in who sends no
/// key, is let through
/// uncounted, with no headers to say an allowance; anything else from such a reader is counted
/// against their account, with the allowance of a caller with no key.
///
/// # Errors
///
/// The answer to give in place of the route's: 429 where an allowance is used up, and the
/// failure where the key could not be looked up or the request has no address.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn counted(
    mediator: &Mediator,
    allowances: &Allowances,
    parts: &Parts,
    asks: Asks,
) -> Result<Counted, Response> {
    let sent = key_of(&parts.headers);
    let carried_key = sent.is_some();
    if asks != Asks::Read && !carried_key && reader_of(&parts.extensions).is_some() {
        return Ok(Counted {
            caller: Caller {
                key: None,
                carried_key,
            },
            headers: HeaderMap::new(),
        });
    }
    let key = match sent {
        None => None,
        Some(key) => mediator
            .query(IdentifyApiKey { key })
            .await
            .map_err(|failure| Failed(failure).into_response())?,
    };
    // Only where no key was sent: one that does not work is counted by the address, whoever is
    // signed in, so that sending a made-up key is no way round the address's allowance either.
    let reader = if carried_key {
        None
    } else {
        reader_of(&parts.extensions)
    };
    // Each kind of caller counts apart, so a key, an account and an address that look alike do not.
    let counted_as = if let Some(key) = &key {
        format!("key:{}", key.key_id)
    } else if let Some(account) = reader {
        format!("account:{account}")
    } else {
        let address = address_of(parts, allowances.believed.as_ref())
            .map_err(|failure| Failed(failure).into_response())?;
        format!("address:{address}")
    };
    let (a_minute, a_day) = match &key {
        Some(key) => (
            u64::try_from(key.per_minute).unwrap_or(0),
            u64::try_from(key.per_day).unwrap_or(0),
        ),
        None => (
            u64::from(REQUESTS_A_MINUTE_WITH_NO_KEY),
            allowances.a_day_with_no_key,
        ),
    };

    let mut headers = HeaderMap::new();
    let (asked, left) = counted_in(&allowances.minute, counted_as.clone());
    headers.insert(LIMIT, HeaderValue::from(a_minute));
    headers.insert(REMAINING, HeaderValue::from(a_minute.saturating_sub(asked)));
    headers.insert(RESET, HeaderValue::from(seconds_of(left)));
    if asked > a_minute {
        return Err(used_up(headers, a_minute, left, "RateLimit.PerMinute"));
    }
    // The day's count says nothing until it refuses, since the minute's headers are the ones a
    // caller reads the allowance by.
    let (asked, left) = counted_in(&allowances.day, counted_as);
    if asked > a_day {
        return Err(used_up(headers, a_day, left, "RateLimit.PerDay"));
    }
    Ok(Counted {
        caller: Caller { key, carried_key },
        headers,
    })
}

// The moment is read under the lock, so that the counts are begun in the order of the moments they
// began at, which is what forgetting the ones that are over relies on.
fn counted_in(counts: &Mutex<Counts>, counted_as: String) -> (u64, Duration) {
    let mut counts = counts.lock().unwrap_or_else(PoisonError::into_inner);
    let (asked, left) = counts.count(counted_as, Instant::now());
    (u64::from(asked), left)
}

// In whole seconds, rounded up, so that a caller who waits as long as it is told is let through.
fn seconds_of(left: Duration) -> u64 {
    left.as_secs() + u64::from(left.subsec_nanos() > 0)
}

// Refused as a failure whose status it chose, so that it is answered as errors.rs answers any
// other, in the API's shape and kept by nobody, and logged as information and not as a warning: a
// caller that has used its allowance is nothing to look at. The headers say the allowance that was
// used up, over whatever the minute's said.
fn used_up(mut headers: HeaderMap, allowed: u64, left: Duration, code: &'static str) -> Response {
    let seconds = seconds_of(left);
    headers.insert(LIMIT, HeaderValue::from(allowed));
    headers.insert(REMAINING, HeaderValue::from(0));
    headers.insert(RESET, HeaderValue::from(seconds));
    headers.insert(RETRY_AFTER, HeaderValue::from(seconds));
    let refusal = WithStatus::new(
        StatusCode::TOO_MANY_REQUESTS,
        format!("Too many requests. Try again in {}.", said_long(seconds)),
    )
    .coded(code)
    .logged_as_information();
    let mut response = Failed(Box::new(refusal)).into_response();
    response.headers_mut().extend(headers);
    response
}

// How long to wait, in the largest unit it reaches, rounded: "59 seconds", "1 minute", "24 hours",
// "1 day".
fn said_long(seconds: u64) -> String {
    let (count, unit) = match seconds {
        0..60 => (seconds, "second"),
        60..3600 => (rounded(seconds, 60), "minute"),
        3600..86_400 => (rounded(seconds, 3600), "hour"),
        _ => (rounded(seconds, 86_400), "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{plural}")
}

fn rounded(seconds: u64, unit: u64) -> u64 {
    (seconds + unit / 2) / unit
}
