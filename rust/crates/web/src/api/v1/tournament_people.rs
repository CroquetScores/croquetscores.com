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
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_manager::AddManager;
use croquetscores_application::operations::tournaments::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::remove_manager::RemoveManager;
use croquetscores_application::operations::tournaments::remove_scorer::RemoveScorer;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::request_body::text_of;
use crate::requested_at::RequestedAt;

/// Somebody made a scorer, by their email address.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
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
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn scorer_taken_off(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let (_, account) = &asked.segments;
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
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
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
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn manager_taken_off(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let (_, account) = &asked.segments;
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
