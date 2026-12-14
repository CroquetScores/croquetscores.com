//! What is done to one of a tournament's teams by asking, with no more said than which
//! (teamActions.feature), as `teamActions.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/teams/{team}/{action}`, with each part named by the part of its
//! id after its kind, so that each is one segment of the address. Each was at `/api/site`, and is
//! only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::archive_team::ArchiveTeam;
use croquetscores_application::operations::tournaments::move_team::MoveTeam;
use croquetscores_application::operations::tournaments::restore_team::RestoreTeam;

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
              ids: Result<Path<(String, String)>, PathRejection>,
              request: Request| {
            team_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, as `teamActions.ts` has one, since they differ only in the command
// sent.
async fn team_changed(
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
    let team = format!("team/{}", asked.segments.1);
    let sent = match action {
        Action::Up => {
            mediator
                .send(MoveTeam::new(writer, tournament, team, "up", at))
                .await
        }
        Action::Down => {
            mediator
                .send(MoveTeam::new(writer, tournament, team, "down", at))
                .await
        }
        Action::Archive => {
            mediator
                .send(ArchiveTeam::new(writer, tournament, team, at))
                .await
        }
        Action::Restore => {
            mediator
                .send(RestoreTeam::new(writer, tournament, team, at))
                .await
        }
    };
    changed(sent, &asked.headers)
}
