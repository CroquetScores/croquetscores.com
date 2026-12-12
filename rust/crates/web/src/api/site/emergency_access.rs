//! What the page for somebody who has come to take the site over asks (inCaseOfEmergency.feature):
//! when the account may next ask, and the asking itself, emailed to the people who hold the site's
//! passwords. Ported from the routes of `src/web/api/site/index.ts` at `/emergency-access`.
//!
//! Any account signed in may ask, since the people it is for have no part in any tournament, and
//! nobody who is not signed in may, as every route of `/api/site` refuses them.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccess;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgain;
use serde_json::{Value, json};

use super::{done, not_to_keep, signed_in_or_refused};
use crate::errors::{Failed, not_there};
use crate::request_body::{said_in, text_of};
use crate::requested_at::RequestedAt;
use crate::site::website_of;

/// The router given, with the routes for asking for emergency access on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_emergency_access(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router.route(
        "/api/site/emergency-access",
        get(when_it_may_be_asked_again)
            .post(ask_for_emergency_access)
            .fallback(|| async { not_there() }),
    )
}

// When the account may ask again, so that the page can say so before a message is written that
// would only be refused: nothing where it may ask now.
async fn when_it_may_be_asked_again(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let until = mediator
        .query(WhenEmergencyAccessMayBeAskedAgain {
            account: reader,
            at: requested_at.moment(),
        })
        .await?;
    let wait_until = until.map_or(Value::Null, |until| Value::from(until.to_iso_string()));
    Ok(not_to_keep(
        StatusCode::OK,
        &json!({ "waitUntil": wait_until }),
    ))
}

// What somebody who has come to take the site over says of who they are and why, with the website
// it was asked on, which says what the email calls the site.
async fn ask_for_emergency_access(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    // The body read before the reader is asked, as Fastify reads it before any handler.
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let asking = AskForEmergencyAccess::new(
        text_of(&said, "message"),
        website_of(&parts.extensions).host(),
        requested_at.moment(),
        Some(reader),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    mediator.send(asking).await?;
    Ok(done())
}
