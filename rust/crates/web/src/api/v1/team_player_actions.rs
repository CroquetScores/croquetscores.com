//! What is done to one of a team's players by asking, with no more said than which
//! (teamPlayerActions.feature), as `teamPlayerActions.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/teams/{team}/players/{player}/{action}`, with each part named by
//! the part of its id after its kind, so that each is one segment of the address. Each was at
//! `/api/site`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::archive_team_player::ArchiveTeamPlayer;
use croquetscores_application::operations::tournaments::move_team_player::MoveTeamPlayer;
use croquetscores_application::operations::tournaments::restore_team_player::RestoreTeamPlayer;

use crate::api::v1::actions::Action;
use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::requested_at::RequestedAt;

/// The route at which `action` is done.
pub fn doing(action: Action) -> MethodRouter<Arc<Mediator>> {
    post(
        move |mediator: State<Arc<Mediator>>,
              allowances: Extension<Arc<Allowances>>,
              requested_at: RequestedAt,
              ids: Result<Path<(String, String, String)>, PathRejection>,
              request: Request| {
            team_player_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, as `teamPlayerActions.ts` has one, since they differ only in the
// command sent.
async fn team_player_changed(
    action: Action,
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let (writer, tournament, at) = (asked.writer, asked.tournament, requested_at.moment());
    let (_, team, player) = &asked.segments;
    let (team, player) = (format!("team/{team}"), format!("team-player/{player}"));
    let sent = match action {
        Action::Up => {
            mediator
                .send(MoveTeamPlayer::new(
                    writer, tournament, team, player, "up", at,
                ))
                .await
        }
        Action::Down => {
            mediator
                .send(MoveTeamPlayer::new(
                    writer, tournament, team, player, "down", at,
                ))
                .await
        }
        Action::Archive => {
            mediator
                .send(ArchiveTeamPlayer::new(writer, tournament, team, player, at))
                .await
        }
        Action::Restore => {
            mediator
                .send(RestoreTeamPlayer::new(writer, tournament, team, player, at))
                .await
        }
    };
    changed(sent, &asked.headers)
}
