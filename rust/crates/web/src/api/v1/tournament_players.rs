//! A tournament's players, added by asking (tournamentPlayers.feature), as `tournamentPlayers.ts`
//! answers it for the TypeScript site: `POST /api/v1/tournaments/{id}/players`, with the tournament
//! named by the part of its id after `tournament/`, so that it is one segment of the address. It was
//! at `/api/site/tournaments/{id}/players`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_player::AddPlayer;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::request_body::player_from;
use crate::requested_at::RequestedAt;

/// A player added, as whoever the request is for adds one, and answered with their id.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_player(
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
    let added = mediator
        .send(AddPlayer::new(
            asked.writer,
            asked.tournament,
            player_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}
