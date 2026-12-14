//! The API's first address, `/api/v0`, kept as a redirect for the apps already calling it
//! (movedFromV0.feature), as `server.ts` keeps it for the TypeScript site. The public API was
//! `/api/v0` until it was accepted, and is `/api/v1` now; an app written against the old address
//! would otherwise be answered "not found" the day it moved, with nothing to say where it went.
//!
//! Answered 308 and not 301 or 302, which a client may answer by asking again with GET, so that a
//! change is sent again as it was. Only whole segments: `/api/v0-notes` is not the API. Not
//! OPTIONS: a browser refuses a redirect in answer to a preflight, and `/api/v1` answers none, so
//! the old address is left to say what the new one does.

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, on};
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;

use crate::errors::{Failed, not_there};
use crate::request_body::said_in;

/// Where the API was.
pub const API_V0_PATH: &str = "/api/v0";

/// The router given, with every address under `/api/v0`, and the address itself, sent to the
/// same address under `/api/v1`.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_moved_from_v0(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    // The methods the TypeScript site sends on: every one but OPTIONS, and the rest Fastify does
    // not route at all.
    let moved = MethodFilter::GET
        .or(MethodFilter::HEAD)
        .or(MethodFilter::POST)
        .or(MethodFilter::PUT)
        .or(MethodFilter::PATCH)
        .or(MethodFilter::DELETE);
    let sent_on = || on(moved, sent_to_v1).fallback(|| async { not_there() });
    router
        .route(API_V0_PATH, sent_on())
        .route(&format!("{API_V0_PATH}/"), sent_on())
        .route(&format!("{API_V0_PATH}/{{*rest}}"), sent_on())
}

// The address as it was asked, the path as it was written and what was asked of it, with
// `/api/v0` at its start made `/api/v1`, so that an encoded slash or a doubled one is sent on as it
// came and stays on the site. The body is read first, as Fastify reads it before any handler, so
// that one that cannot be read is refused here as it is there.
async fn sent_to_v1(request: Request) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    if parts.method != Method::GET && parts.method != Method::HEAD {
        said_in(&parts.headers, body).await?;
    }
    let asked = parts
        .uri
        .path_and_query()
        .map_or_else(|| parts.uri.path(), |asked| asked.as_str());
    let moved = format!("/api/v1{}", &asked[API_V0_PATH.len()..]);
    // An address that was asked can always be said back, as the parser of what was asked takes
    // nothing a header cannot carry; were it ever not so, a redirect with nowhere to go, which a
    // client may keep for good, is worse than the failure being seen.
    let location = HeaderValue::from_str(&moved).map_err(|refused| {
        Failure::from(format!(
            "The address {moved} an app was sent to could not be said in a header: {refused}"
        ))
    })?;
    let mut answer = StatusCode::PERMANENT_REDIRECT.into_response();
    answer.headers_mut().insert(LOCATION, location);
    Ok(answer)
}
