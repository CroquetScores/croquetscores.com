//! `POST /api/v1/tournaments`: a tournament created (createTournament.feature), as
//! `createTournament.ts` answers it for the TypeScript site. What the new tournament page sends, and
//! the same for an app. It was at `/api/site/tournaments`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::create_tournament::CreateTournament;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::with_headers;
use crate::api::v1::writer::asked_to_create;
use crate::errors::Failed;
use crate::request_body::tournament_from;
use crate::requested_at::RequestedAt;
use crate::site::website_of;

/// A tournament created on the website the request came to, managed by whoever the request is
/// for, and answered with its id and where the site shows it.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn create_tournament(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    let website = website_of(request.extensions()).host().to_owned();
    let asked = match asked_to_create(&mediator, &allowances, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let created = mediator
        .send(CreateTournament::new(
            asked.writer,
            website,
            tournament_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    let answer = match created {
        Ok(created) => (
            StatusCode::CREATED,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            serde_json::json!({
                "id": created.id.value(),
                "address": created.address.to_string(),
            })
            .to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, &asked.headers)
}
