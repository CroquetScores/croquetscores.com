//! `GET /api/v1/advantage-golf-croquet`: whether the website offers Advantage Golf Croquet
//! (advantage.feature), so that the competition dialog and the test dialog offer the choice only
//! where a request that makes it is answered. Open to anybody, as the answer is the same for every
//! reader of a website, and counted as a list a form chooses from, as the sports are (sports.rs).
//! It was at `/api/site/advantage-golf-croquet`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use serde_json::json;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::with_headers;
use crate::serving::advantage_golf_croquet::AdvantageOffered;

/// Whether the website the request was served as offers Advantage Golf Croquet, as
/// `{"offered": true}` or `false`, kept by nobody, since it changes as the site's setting does.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn advantage_offered(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(advantage): Extension<AdvantageOffered>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match counted(&mediator, &allowances, &parts, Asks::Choices).await {
            Ok(counted) => counted,
            Err(refused) => return refused,
        };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let answer = (
        StatusCode::OK,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        json!({ "offered": advantage.to(&parts.extensions) }).to_string(),
    )
        .into_response();
    with_headers(answer, &headers)
}
