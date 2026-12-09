//! The people who have a part in a tournament, made and taken off by asking
//! (tournamentPeople.feature), as `tournamentPeople.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/scorers` and `.../managers`, and the removal of one at
//! `.../{account}/remove`, with the tournament and the account each named by the part of its id
//! after its kind, so that each is one segment of the address. Each was at
//! `/api/site/tournaments/{id}`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_manager::AddManager;
use croquetscores_application::operations::tournaments::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::remove_manager::RemoveManager;
use croquetscores_application::operations::tournaments::remove_scorer::RemoveScorer;
use serde_json::Value;

use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::writer::writer_of;
use crate::api::v1::{admitted, with_headers};
use crate::errors::Failed;
use crate::request_body::{said_in, text_of};
use crate::requested_at::RequestedAt;

/// Somebody made a scorer, by their email address.
pub async fn scorer_made(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let sent = mediator
        .send(AddScorer::new(
            asked.writer,
            asked.tournament,
            text_of(&asked.said, "emailAddress"),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// A scorer taken off, by the part of their account's id after `account/`.
pub async fn scorer_taken_off(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let (id, account) = split(ids);
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let sent = mediator
        .send(RemoveScorer::new(
            asked.writer,
            asked.tournament,
            format!("account/{account}"),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// Somebody made a manager, by their email address.
pub async fn manager_made(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let sent = mediator
        .send(AddManager::new(
            asked.writer,
            asked.tournament,
            text_of(&asked.said, "emailAddress"),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// A manager taken off, by the part of their account's id after `account/`.
pub async fn manager_taken_off(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let (id, account) = split(ids);
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let sent = mediator
        .send(RemoveManager::new(
            asked.writer,
            asked.tournament,
            format!("account/{account}"),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

// What the four routes share before each sends its own command, kept together so that each goes
// through the same steps in the same order.
struct Asked {
    writer: String,
    tournament: String,
    said: Value,
    headers: HeaderMap,
}

// The tournament and the account of a removal, the account being nothing where the address could
// not be read, which the tournament's id then answers for.
fn split(
    ids: Result<Path<(String, String)>, PathRejection>,
) -> (Result<Path<String>, PathRejection>, String) {
    match ids {
        Ok(Path((id, account))) => (Ok(Path(id)), account),
        Err(rejection) => (Err(rejection), String::new()),
    }
}

// In the order the TypeScript site goes: the request counted and its ids each found one segment,
// then its body read, as Fastify reads
// it before any handler, then whose it is. Every answer but the count's own carries what the count
// says of the allowance. An address whose segments could not be read is answered as axum answers
// one, after it is counted, as every request is.
async fn asked_to_change(
    mediator: &Mediator,
    allowances: &Allowances,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Result<Asked, Response> {
    let (mut parts, body) = request.into_parts();
    let Counted { caller, headers } =
        admitted(mediator, allowances, &mut parts, Asks::Change).await?;
    let id = match id {
        Ok(Path(id)) => id,
        Err(rejection) => return Err(with_headers(rejection.into_response(), &headers)),
    };
    let said = match said_in(&parts.headers, body).await {
        Ok(said) => said,
        Err(refused) => return Err(with_headers(refused.into_response(), &headers)),
    };
    let tournament = format!("tournament/{id}");
    let writer = writer_of(&caller, &parts.extensions, Some(&tournament))
        .map_err(|refused| with_headers(refused, &headers))?;
    Ok(Asked {
        writer,
        tournament,
        said,
        headers,
    })
}

// Nothing to say where the change was made, and kept by nobody; what the tournament refused is
// answered as the API answers any refusal.
fn changed(sent: Result<(), Failure>, headers: &HeaderMap) -> Response {
    let answer = match sent {
        Ok(()) => (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, headers)
}
