//! What is done to one of a tournament's players by asking, with no more said than which
//! (`tournament_player_actions.feature`): `POST
//! /api/v1/tournaments/{id}/players/{player}/{action}`, with each part named by the part of its id
//! after its kind, so that each is one segment of the address. Each was at `/api/site`, and is only
//! here now.
//!
//! A player is also put straight into a place with `POST
//! /api/v1/tournaments/{id}/players/{player}/move?place=n`, the place counted among those in use,
//! so that a player dragged several places is moved in one request.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayer;
use croquetscores_application::operations::tournaments::its_players::move_player::MovePlayer;
use croquetscores_application::operations::tournaments::its_players::restore_player::RestorePlayer;

use crate::api::v1::actions::Action;
use crate::api::v1::of_competitions::places::{invalid, place_of, places_in};
use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::requests::requested_at::RequestedAt;

/// The route at which `action` is done.
pub fn doing(action: Action) -> MethodRouter<Arc<Mediator>> {
    post(
        move |mediator: State<Arc<Mediator>>,
              allowances: Extension<Arc<Allowances>>,
              requested_at: RequestedAt,
              ids: Result<Path<(String, String)>, PathRejection>,
              request: Request| {
            player_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, since they differ only in the command sent.
async fn player_changed(
    action: Action,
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
    let (writer, tournament, at) = (asked.writer, asked.tournament, requested_at.moment());
    let player = format!("tournament-player/{}", asked.segments.1);
    let sent = match action {
        Action::Up => {
            mediator
                .send(MovePlayer::new(writer, tournament, player, "up", at))
                .await
        }
        Action::Down => {
            mediator
                .send(MovePlayer::new(writer, tournament, player, "down", at))
                .await
        }
        Action::Archive => {
            mediator
                .send(ArchivePlayer::new(writer, tournament, player, at))
                .await
        }
        Action::Restore => {
            mediator
                .send(RestorePlayer::new(writer, tournament, player, at))
                .await
        }
    };
    changed(sent, &asked.headers)
}

/// The route at which the player is put in the place `?place=` names, the first being 1, counted
/// among those in use: the same command as up and down, with the way to move `to`, so that an order
/// is worked out one way however far a player is moved. It is a route of its own rather than an
/// action of the four, since a team and a team's player, which share them, take no place.
pub fn moving_to_a_place() -> MethodRouter<Arc<Mediator>> {
    post(
        |mediator: State<Arc<Mediator>>,
         allowances: Extension<Arc<Allowances>>,
         requested_at: RequestedAt,
         ids: Result<Path<(String, String)>, PathRejection>,
         request: Request| {
            player_placed(mediator, allowances, requested_at, ids, request)
        },
    )
}

async fn player_placed(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let places = places_in(request.uri());
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    // Judged after whose the change is, so that a caller who may not make the change is refused
    // as one whatever place they sent. A move has to say where to, since a move to no place
    // would be a move up or down by another name, which have routes of their own.
    let Ok(Some(place)) = place_of(&places) else {
        return invalid("A place is a whole number from 1.", "place", &asked.headers);
    };
    let (writer, tournament, at) = (asked.writer, asked.tournament, requested_at.moment());
    let player = format!("tournament-player/{}", asked.segments.1);
    let sent = mediator
        .send(MovePlayer::new(writer, tournament, player, "to", at).to_place(Some(place)))
        .await;
    changed(sent, &asked.headers)
}
