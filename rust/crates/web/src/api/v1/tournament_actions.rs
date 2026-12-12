//! What is done to a tournament by asking, with no more said than which
//! (tournamentActions.feature), as `tournamentActions.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/{action}`, archived or restored, with the tournament named by the
//! part of its id after `tournament/`, so that the id is one segment of the address. Each was at
//! `/api/site/tournaments`, and is only here now. An administrator's judgements, taking notable
//! status away and deleting a test tournament, are not: they are for the website's own pages, and
//! are at `/api/site` (api/site/administrator.rs).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournament;
use croquetscores_application::operations::tournaments::restore_tournament::RestoreTournament;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::requested_at::RequestedAt;

/// The tournament archived, as whoever the request is for archives it.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn archive(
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
        .send(ArchiveTournament::new(
            asked.writer,
            asked.tournament,
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// The tournament restored, as whoever the request is for restores it.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn restore(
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
        .send(RestoreTournament::new(
            asked.writer,
            asked.tournament,
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}
