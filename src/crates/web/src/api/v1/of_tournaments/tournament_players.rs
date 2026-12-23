//! A tournament's players, added by asking (`tournament_players.feature`): `POST
//! /api/v1/tournaments/{id}/players`, with the tournament named by the part of its id after
//! `tournament/`, so that it is one segment of the address. It was at
//! `/api/site/tournaments/{id}/players`, and is only here now. One is corrected by asking `POST
//! .../players/{player}/correct`, with the player named by the part of their id after
//! `tournament-player/`, which was a `PUT` to `/api/site/tournaments/{id}/players/{player}`.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_players::add_player::AddPlayer;
use croquetscores_application::operations::tournaments::its_players::update_player::UpdatePlayer;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed, made};
use crate::requests::body::player_from;
use crate::requests::requested_at::RequestedAt;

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

/// A player corrected, everything they are said again, as the player dialog sends it: their name,
/// what they represent, their handicap, the flag they fly and the world ranking player they are
/// tied to, where they are tied to one.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn correct_player(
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
    let sent = mediator
        .send(UpdatePlayer::new(
            asked.writer,
            asked.tournament,
            format!("tournament-player/{}", asked.segments.1),
            player_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}
