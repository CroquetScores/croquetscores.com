//! The site's test control (test_control.feature, SETUP.md section 8.3): what lets the specs of the
//! website alone set up a site they know only by its address. A site is given it by
//! `TEST_CONTROL_TOKEN`, which it refuses to start with over any database the specs did not make
//! (config.rs), and every call to it carries the token, or is answered exactly as an address that
//! is not there would be.
//!
//! It is the one way of changing a running site that is not a reader's, so it is guarded twice, and
//! each guard is enough alone. A site that was not given a token has no control at all: the
//! composition root lays none over it (server.rs), so there is nothing that could answer for one.
//! And a site that was given a token hands a call to the control only when the call carries it.
//!
//! What `testControl.ts` does with a Fastify hook over a plugin of routes is a layer here, as the
//! control of the event store is (test_control_event_store.rs): a call without the token goes on to
//! the router as if nothing had seen it, and is answered by whatever the router answers for an
//! address it does not have. A guard inside the control's own routes would have to imitate that
//! answer, and could be told from it the moment the two differed.
//!
//! What the control can do comes with the rule of its feature that says it. So far it can be asked
//! the time the site believes it is, have that time set, and be made to forget what the site kept.

use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::failure::Failure;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgPool};
use subtle::ConstantTimeEq;
use tower::ServiceExt;

use crate::errors::Failed;
use crate::requested_at::Clock;

/// The header a call to the test control carries its token in.
pub const TEST_CONTROL_HEADER: &str = "x-test-control";

// Where every call to the control is made, beneath, as the TypeScript site has it.
const PREFIX: &str = "/__test";

/// Whether `headers`, those a call came with, carry the token `expected`.
///
/// Carried once: a call with the header twice is refused, whichever of the two is right, as the
/// TypeScript site refuses one, which Node hands over as the two joined into one.
///
/// Compared in a time that does not depend on how much of it is right, so that how long a refusal
/// takes says nothing of the token. Its length is not hidden, as it is not by the TypeScript
/// site's, since a token long enough not to be guessed is not found by knowing how long it is.
#[must_use]
pub fn same_token(headers: &HeaderMap, expected: &str) -> bool {
    let mut carried = headers.get_all(TEST_CONTROL_HEADER).iter();
    match (carried.next(), carried.next()) {
        (Some(given), None) => {
            let given = given.as_bytes();
            let expected = expected.as_bytes();
            given.len() == expected.len() && bool::from(given.ct_eq(expected))
        }
        _ => false,
    }
}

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

    /// Sets the time to `moment`, from which it goes on.
    pub fn set(&self, moment: Timestamp) {
        let distance = moment.duration_since(self.beneath().timestamp());
        *self.lock() = distance;
    }

    /// Puts the time back to the one beneath it.
    pub fn reset(&self) {
        *self.lock() = SignedDuration::ZERO;
    }

    fn beneath(&self) -> jiff::Zoned {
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

/// The test control of a site that was given a token, and what it answers with.
///
/// Made only by the composition root, from the token the site's settings gave it, so that a site
/// whose settings gave none has no control to lay over it.
#[derive(Clone)]
pub struct TestControl {
    token: Arc<str>,
    clock: SettableClock,
    pool: PgPool,
}

// The token is left out, so that nothing that writes down the control writes it down.
impl std::fmt::Debug for TestControl {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestControl")
            .finish_non_exhaustive()
    }
}

impl TestControl {
    /// The control that answers only to `token`, telling and setting the time by `clock`, the one
    /// the site is served with, and forgetting what the site kept in the database `pool` reaches.
    #[must_use]
    pub fn new(token: &str, clock: SettableClock, pool: PgPool) -> Self {
        Self {
            token: Arc::from(token),
            clock,
            pool,
        }
    }

    /// The clock the control sets, which the site with it is served with.
    #[must_use]
    pub fn clock(&self) -> Clock {
        self.clock.clock()
    }

    // What the control answers, beneath its prefix. Asked only by a call that carried the token.
    // Each route is written out whole rather than nested under the prefix, since what is handed on
    // is set on the routes as they are, and a router nested inside another keeps its own.
    fn routes(&self) -> Router {
        let (told, set, reset) = (self.clock.clone(), self.clock.clone(), self.clock.clone());
        let pool = self.pool.clone();
        Router::new()
            .route(
                &format!("{PREFIX}/clock"),
                get(move || now(told.clock()))
                    .post(move |request: Request| set_the_clock(set.clone(), request)),
            )
            .route(
                &format!("{PREFIX}/reset"),
                post(move || forget(pool.clone(), reset.clone())),
            )
            .method_not_allowed_fallback(hand_on)
            .fallback(hand_on)
    }
}

// A call the control has nothing for, handed on to the rest of the site. The rest of the site is
// what the layer put on the call as it reached the control, since the routes are made once and a
// call's way on is its own, and it is taken off again so that the call goes on as it came. The
// router puts nothing else on a call: what it can put there, the route it matched, is left out of
// the features axum is built with (Cargo.toml).
async fn hand_on(mut request: Request) -> Response {
    match request.extensions_mut().remove::<Next>() {
        Some(next) => next.run(request).await,
        // Not reached: the routes are asked only by the layer, which puts the way on there first.
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

// The time the site believes it is, as the TypeScript site writes it: in UTC, to the millisecond.
async fn now(clock: Clock) -> Response {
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

// More than a moment could ever be written in. The TypeScript site's limit on a body, which is
// Fastify's, as the event store's control has it (test_control_event_store.rs).
const BODY_LIMIT: usize = 1024 * 1024;

// Sets the time to the moment the body names, as `{"now": "2031-03-04T05:06:07Z"}`.
//
// A body that names no moment, or that is not one the site can read, is refused as having none,
// as the TypeScript site refuses a body that has no `now` written as text. So is a body not said to
// be JSON, or too large to be read, which the TypeScript site answers with a failure of Fastify's
// own: either way the call is refused and the clock is not moved. What is taken as a moment is an
// instant written with its offset, which every moment the specs set is. The TypeScript site takes
// whatever JavaScript's `Date` makes something of, which is more than that; what a time that is
// not one is, is for the clock's own rule to say.
async fn set_the_clock(clock: SettableClock, request: Request) -> Response {
    let json = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    let read = if json {
        to_bytes(request.into_body(), BODY_LIMIT).await.ok()
    } else {
        None
    };
    let said = read.and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let Some(Value::String(moment)) = said.as_ref().and_then(|said| said.get("now")) else {
        return refused("TestControl.NowMissing");
    };
    let Ok(moment) = moment.parse::<Timestamp>() else {
        return refused("TestControl.NowNotAMoment");
    };
    clock.set(moment);
    StatusCode::NO_CONTENT.into_response()
}

// A call refused for what it asked, answered with the code alone, as the TypeScript site answers.
fn refused(code: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": code }).to_string(),
    )
        .into_response()
}

// Forgets what the site kept, then puts the clock back, in that order, as the TypeScript site
// does: a scenario begins by having the site forget what the last one left, the time it set
// included. What else the TypeScript site puts back with them (its `onReset`) is what other parts
// of its control can change, which come to this one with the rules that say them.
async fn forget(pool: PgPool, clock: SettableClock) -> Response {
    if let Err(failure) = forget_everything(&pool).await {
        return Failed(failure).into_response();
    }
    clock.reset();
    StatusCode::NO_CONTENT.into_response()
}

// What a scenario leaves behind and the next must not find: everything the site keeps, but for the
// record of which migrations were run, without which the next start would run them again, and the
// help's search index, which is a copy of files and is not made again for each scenario.
const KEPT_ACROSS_SCENARIOS: [&str; 3] = [
    "schema_migrations",
    "help_search_pages",
    "help_search_state",
];

// Left alone as well, and here on purpose where the TypeScript site is not: a table whose name
// begins with `import` is what the import from the old sites keeps, and is never emptied, by
// anything but the import (AI.md section 9). The TypeScript site's forgetting empties them with the
// rest; that is said of it in the pull request that brought this, and left for whoever looks after
// the TypeScript site.
const NEVER_TOUCHED: &str = "import";

// Whether the table called `name` is emptied when the site forgets.
fn forgotten(name: &str) -> bool {
    !KEPT_ACROSS_SCENARIOS.contains(&name) && !name.starts_with(NEVER_TOUCHED)
}

// Only a site given the token has a control to ask this of, and a site refuses a token over any
// database the specs did not make (config.rs), so the database emptied here is one the specs made.
//
// Every name is one Postgres gave, read from pg_tables, and is quoted as a name is, so nothing
// written by a caller reaches the statement. One statement, so that no table waits on another's
// foreign key. Without the cascade the TypeScript site asks for: every table the forgetting empties
// is in the statement already, so a cascade could only reach a table it leaves alone, such as one
// the import keeps, and a statement that would have to empty one of those fails instead.
async fn forget_everything(pool: &PgPool) -> Result<(), Failure> {
    let names: Vec<String> =
        sqlx::query_scalar("select tablename::text from pg_tables where schemaname = 'public'")
            .fetch_all(pool)
            .await?;
    let tables: Vec<String> = names
        .iter()
        .filter(|name| forgotten(name))
        .map(|name| format!("public.\"{}\"", name.replace('"', "\"\"")))
        .collect();
    if tables.is_empty() {
        return Ok(());
    }
    let truncate = format!("truncate {} restart identity", tables.join(", "));
    sqlx::query(AssertSqlSafe(truncate)).execute(pool).await?;
    Ok(())
}

/// The router given, with `control` laid over it: a call beneath the control's prefix that carries
/// its token, to an address and in a way the control answers, is answered by the control, and every
/// other request goes on to the router as it would have without it. Laid over the router once its
/// routes are on it, since a layer covers only the routes already there.
///
/// A call the control has nothing for is handed on even when it carries the token, so that it is
/// answered as an address that is not there is, and so that another part of the control laid
/// beneath this one, as the control of the event store is (test_control_event_store.rs), is
/// reached whichever order the two are laid in. That covers a call to one of its addresses in a
/// way it does not answer, which the router alone would answer as one it does not allow, and the
/// TypeScript site answers as an address that is not there.
pub fn register_test_control(router: Router, control: &TestControl) -> Router {
    let token = Arc::clone(&control.token);
    let routes = control.routes();
    router.layer(from_fn(move |mut request: Request, next: Next| {
        let token = Arc::clone(&token);
        let routes = routes.clone();
        async move {
            if !is_to_the_control(request.uri().path()) || !same_token(request.headers(), &token) {
                return next.run(request).await;
            }
            request.extensions_mut().insert(next);
            let answered: Result<Response, Infallible> = routes.oneshot(request).await;
            match answered {
                Ok(response) => response,
                Err(never) => match never {},
            }
        }
    }))
}

// Whole segments of the path, as it was sent: /__testing is not the control.
fn is_to_the_control(path: &str) -> bool {
    path.strip_prefix(PREFIX)
        .is_some_and(|rest| rest.starts_with('/'))
}
