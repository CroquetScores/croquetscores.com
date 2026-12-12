//! A tournament's teams and their players, added by asking (tournamentTeams.feature), as
//! `tournamentTeams.ts` answers it for the TypeScript site: `POST /api/v1/tournaments/{id}/teams`
//! and `POST /api/v1/tournaments/{id}/teams/{team}/players`, with the tournament and the team each
//! named by the part of its id after its kind, so that each is one segment of the address. Each was
//! at `/api/site/tournaments/{id}/teams`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_team::AddTeam;
use croquetscores_application::operations::tournaments::add_team_player::AddTeamPlayer;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::request_body::{team_from, team_player_from};
use crate::requested_at::RequestedAt;

/// A team added, as whoever the request is for adds one, and answered with its id.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_team(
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
        .send(AddTeam::new(
            asked.writer,
            asked.tournament,
            team_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}

/// A player added to a team, as the team player dialog sends them: their name, which is all a
/// player in a team has, and their world ranking name where they have one. Answered with their id.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_team_player(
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
    let team = format!("team/{}", asked.segments.1);
    let added = mediator
        .send(AddTeamPlayer::new(
            asked.writer,
            asked.tournament,
            team,
            team_player_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}
