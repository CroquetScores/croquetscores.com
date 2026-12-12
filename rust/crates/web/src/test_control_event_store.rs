//! What lets a scenario hold the public API to the read models (`test_control_event_store.feature`):
//! while it is told to, a read of the event store made for a request to /api/v1 fails that
//! request, so that an endpoint that goes back to the events is seen to rather than quietly
//! working. Only the API's requests are held to it, and only reads are refused, so the site goes
//! on writing as it does and the scenario can set up what it asks about through the site's own
//! pages.
//!
//! The store that refuses is the infrastructure's, which a site with the test control is to be
//! given and a site in production is not, so it is known here only by what is asked of it
//! ([`ReadsRefusable`]), and named by the composition root (server.rs). What is here says which
//! requests are the API's, and lets a scenario say whether to refuse.
//!
//! What `testControlEventStore.ts` does with a Fastify hook and a plugin of routes is two layers
//! here, as the security headers are (`security_headers.rs`). The control is a layer and not a route
//! so that a call without the token goes on to the router as if nothing had seen it, and is
//! answered by whatever the router answers for an address it does not have: a route of its own
//! would have to imitate that answer, and could be told from it the moment the two differed.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};

use crate::test_control::same_token;

/// The serving of a request, from the part that marks it to its answer.
pub type Work = Pin<Box<dyn Future<Output = Response> + Send>>;

/// What the site asks of a store whose reads can be refused.
pub trait ReadsRefusable: Send + Sync + 'static {
    /// Whether a read by marked work is refused from now on.
    fn refuse(&self, refused: bool);

    /// `work` marked, together with everything it goes on to do.
    fn marked(&self, work: Work) -> Work;
}

// Where the control is called, under the prefix every call to the control is made to.
const API_READS: &str = "/__test/event-store/api-reads";

// More than whether to refuse could ever be written in. The TypeScript site's limit on a body,
// which is Fastify's.
const BODY_LIMIT: usize = 1024 * 1024;

/// The router given, with each request to the API marked for everything it goes on to do until its
/// answer is made. Laid over the router once its routes are on it, since a layer covers only the
/// routes already there.
///
/// A body sent after the answer is made, as a stream is, is sent outside the mark, so a route of
/// the API that read the events while its body streamed would not be refused. None does: an answer
/// of the API's is made whole before it is sent.
pub fn mark_requests_to_the_api<S>(router: Router<S>, store: Arc<dyn ReadsRefusable>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(move |request: Request, next: Next| {
        let store = Arc::clone(&store);
        async move {
            let to_the_api = is_to_the_api(request.uri().path());
            let work: Work = Box::pin(next.run(request));
            if to_the_api {
                store.marked(work).await
            } else {
                work.await
            }
        }
    }))
}

// The path alone, and whole segments of it: /api/v1-notes is not the API, and a query string does
// not make a request something else. The path is as it was sent, as Fastify's url is.
fn is_to_the_api(path: &str) -> bool {
    path == "/api/v1" || path.starts_with("/api/v1/")
}

/// The router given, with what says whether the API may read the events laid over it, answering
/// only to `token`.
pub fn register_test_control_event_store<S>(
    router: Router<S>,
    token: &str,
    store: Arc<dyn ReadsRefusable>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let token: Arc<str> = Arc::from(token);
    router.layer(from_fn(move |request: Request, next: Next| {
        let token = Arc::clone(&token);
        let store = Arc::clone(&store);
        async move {
            let is_the_control =
                request.method() == Method::POST && request.uri().path() == API_READS;
            if !is_the_control || !same_token(request.headers(), &token) {
                return next.run(request).await;
            }
            let json = request
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|kind| kind.to_str().ok())
                .is_some_and(|kind| kind.starts_with("application/json"));
            told(store.as_ref(), json, request.into_body()).await
        }
    }))
}

// Whether to refuse, as the body says it in JSON, and nothing done where it does not say. A body
// that is not JSON, or too large to be read, says nothing, which the TypeScript site answers with a
// failure of Fastify's own rather than this one: either way the call is refused and nothing is
// changed, which is all a scenario needs to be told.
async fn told(store: &dyn ReadsRefusable, json: bool, body: Body) -> Response {
    let read = if json {
        to_bytes(body, BODY_LIMIT).await.ok()
    } else {
        None
    };
    let said = read
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|body| body.get("refused").and_then(serde_json::Value::as_bool));
    let Some(refused) = said else {
        return (
            StatusCode::BAD_REQUEST,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            r#"{"code":"TestControl.NotWhetherRefused"}"#,
        )
            .into_response();
    };
    store.refuse(refused);
    StatusCode::OK.into_response()
}
