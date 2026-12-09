//! What is done to one of a tournament's players by asking, with no more said than which
//! (tournamentPlayerActions.feature), as `tournamentPlayerActions.ts` answers it for the
//! TypeScript site: `POST /api/v1/tournaments/{id}/players/{player}/{action}`, with each part named
//! by the part of its id after its kind, so that each is one segment of the address. Each was at
//! `/api/site`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::archive_player::ArchivePlayer;
use croquetscores_application::operations::tournaments::move_player::MovePlayer;
use croquetscores_application::operations::tournaments::restore_player::RestorePlayer;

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
            player_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, as `tournamentPlayerActions.ts` has one, since they differ only in the
// command sent.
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
