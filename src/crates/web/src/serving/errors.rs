//! Errors map in one place (errors.feature), so that no route decides for itself what a failure
//! looks like to a caller.
//!
//! A route that fails answers with the failure and nothing else ([`Failed`]), and one that finds
//! nothing at its address with [`not_there`]: each a bare status, carrying among the answer's
//! extensions what went wrong, for the layer here to turn into what the caller is shown. A route
//! here answers rather than throws, so the mapping is a layer laid outside the routes, which sees
//! every answer and says the ones that carry a failure. A failure a layer meets is answered the
//! same way, as the reader's is (`ReaderNotFound`, reader.rs).
//!
//! It is laid outside what decides the reader's language and theme, who they are and which
//! website they asked, since an error page is a page of the site like any other and is drawn with
//! all of them. Each of those keeps what it decided on the answer as well as the request, which is
//! what this reads them from: the request has gone by the time the answer comes back.
//!
//! The one shape of the public API's errors is here too, as [`api_error`]: the API's
//! routes and this both say it, and neither stands on the other.

// The parts, a module for each.
mod answers;
mod failures;
mod logging;
mod mapping;
mod refusals;
mod with_status;

pub(crate) use answers::encode_uri_component;
pub use logging::{ErrorReport, FailedRequest, Logger, RequestLog, ServerLogger};
pub use mapping::{ErrorMapping, map_errors};
pub use with_status::WithStatus;

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::failure::Failure;
use serde_json::{Value, json};

/// The body of an error of the public API, in its one shape: the code, which is the contract, the
/// message, for whoever reads it, and the field of the request that was wrong, where one was.
#[must_use]
pub fn api_error(code: &str, message: &str, field: Option<&str>) -> Value {
    let mut body = json!({ "code": code, "message": message });
    if let Some(field) = field {
        body["field"] = Value::from(field);
    }
    body
}

/// What a route answers with when what it was asked failed: the failure, for the mapping to say.
/// Its status is the one the failure chose ([`WithStatus`]), or the server's own failure.
#[derive(Debug)]
pub struct Failed(pub Failure);

impl From<Failure> for Failed {
    fn from(failure: Failure) -> Self {
        Self(failure)
    }
}

// What an answer carries for the mapping: the failure that has to be said. Shared, since an
// extension has to be cloneable and a failure is not.
#[derive(Clone)]
struct Unanswered(Arc<Failure>);

// What an answer carries for the mapping where there was nothing at the address asked.
#[derive(Clone, Copy)]
struct NothingThere;

impl IntoResponse for Failed {
    fn into_response(self) -> Response {
        // The status alone, so that a router the mapping is not laid over still answers with what
        // the failure was; and nothing of what went wrong, which is not for the caller.
        let status = self
            .0
            .downcast_ref::<WithStatus>()
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |chosen| chosen.status);
        let mut response = status.into_response();
        response
            .extensions_mut()
            .insert(Unanswered(Arc::new(self.0)));
        response
    }
}

/// What a route, or the site, answers with where there is nothing at the address asked: the
/// status alone, for the mapping to say.
#[must_use]
pub fn not_there() -> Response {
    let mut response = StatusCode::NOT_FOUND.into_response();
    response.extensions_mut().insert(NothingThere);
    response
}

/// The routes given, with an address holding a null character answered as not there before any
/// of them is asked (errors.feature). The database refuses any text holding one, so a route that
/// looked such an address up would fail as the server failing, and no page of the site has one in
/// its address. Said once here so that no route has to remember to, and its query is held to the
/// same, since a route that searches hands what it was asked to the database in the same way.
///
/// The escape is looked for rather than the character, since an address can carry the
/// character only escaped. It is laid on the routes and their fallback, beneath what places
/// the request on a website, since the page that says nothing is there is drawn with that.
///
/// It is over the limits some routes carry, the site's files' and the API's daily allowance among
/// them, so such an address is not counted against them. That is left so on purpose: a limit is
/// there to spare what a route does, and an address refused here reaches no route, no file and no
/// database, so there is nothing for one to spare. Laying this beneath each limit instead would
/// mean laying it on every route that has one, which a route added later could forget.
pub fn not_there_with_null_characters<S>(routes: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    routes.layer(from_fn(|request: Request, next: Next| async move {
        let holds_one = request
            .uri()
            .path_and_query()
            .is_some_and(|address| address.as_str().contains("%00"));
        if holds_one {
            not_there()
        } else {
            next.run(request).await
        }
    }))
}
