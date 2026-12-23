//! What is done to one of a tournament's competitions by asking, with no more said than which
//! (`competition_actions.feature`): `POST
//! /api/v1/tournaments/{id}/competitions/{competition}/{action}`, with the tournament and the
//! competition each named by the part of its id after its kind, so that each is one segment of the
//! address. Each was at `/api/site/tournaments/{id}/competitions/{competition}`, and is only here
//! now.
//!
//! A competition is also put straight into a place with `POST
//! /api/v1/tournaments/{id}/competitions/{competition}/move?place=n`, the place counted among those
//! in use, so that a competition dragged several places is moved in one request.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_competitions::archive_competition::ArchiveCompetition;
use croquetscores_application::operations::tournaments::its_competitions::move_competition::MoveCompetition;
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetition;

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
            competition_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, since they differ only in the command sent.
async fn competition_changed(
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
    let competition = format!("competition/{}", asked.segments.1);
    let sent = match action {
        Action::Up => {
            mediator
                .send(MoveCompetition::new(
                    writer,
                    tournament,
                    competition,
                    "up",
                    at,
                ))
                .await
        }
        Action::Down => {
            mediator
                .send(MoveCompetition::new(
                    writer,
                    tournament,
                    competition,
                    "down",
                    at,
                ))
                .await
        }
        Action::Archive => {
            mediator
                .send(ArchiveCompetition::new(writer, tournament, competition, at))
                .await
        }
        Action::Restore => {
            mediator
                .send(RestoreCompetition::new(writer, tournament, competition, at))
                .await
        }
    };
    changed(sent, &asked.headers)
}

/// The route at which the competition is put in the place `?place=` names, the first being 1,
/// counted among those in use: the same command as up and down, with the way to move `to`, so that
/// an order is worked out one way however far a competition is moved. It is a route of its own
/// rather than an action of the four, since a team and a team's player, which share them, take no
/// place.
pub fn moving_to_a_place() -> MethodRouter<Arc<Mediator>> {
    post(
        |mediator: State<Arc<Mediator>>,
         allowances: Extension<Arc<Allowances>>,
         requested_at: RequestedAt,
         ids: Result<Path<(String, String)>, PathRejection>,
         request: Request| {
            competition_placed(mediator, allowances, requested_at, ids, request)
        },
    )
}

async fn competition_placed(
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
    let competition = format!("competition/{}", asked.segments.1);
    let sent = mediator
        .send(MoveCompetition::new(writer, tournament, competition, "to", at).to_place(Some(place)))
        .await;
    changed(sent, &asked.headers)
}
