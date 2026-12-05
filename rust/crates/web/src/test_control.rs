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
//! the time the site believes it is.

use std::convert::Infallible;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use subtle::ConstantTimeEq;
use tower::ServiceExt;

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

/// The test control of a site that was given a token, and what it answers with.
///
/// Made only by the composition root, from the token the site's settings gave it, so that a site
/// whose settings gave none has no control to lay over it.
#[derive(Clone)]
pub struct TestControl {
    token: Arc<str>,
    clock: Clock,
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
    /// The control that answers only to `token`, telling the time by `clock`, the site's own.
    #[must_use]
    pub fn new(token: &str, clock: Clock) -> Self {
        Self {
            token: Arc::from(token),
            clock,
        }
    }

    // What the control answers, beneath its prefix. Asked only by a call that carried the token.
    // Each route is written out whole rather than nested under the prefix, since what is handed on
    // is set on the routes as they are, and a router nested inside another keeps its own.
    fn routes(&self) -> Router {
        let clock = Arc::clone(&self.clock);
        Router::new()
            .route(
                &format!("{PREFIX}/clock"),
                get(move || now(Arc::clone(&clock))),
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
