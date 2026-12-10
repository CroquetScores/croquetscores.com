//! What is done to one of a tournament's competitions by asking, with no more said than which
//! (competitionActions.feature), as `competitionActions.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/{action}`, with the tournament and the
//! competition each named by the part of its id after its kind, so that each is one segment of the
//! address. Each was at `/api/site/tournaments/{id}/competitions/{competition}`, and is only here
//! now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetition;
use croquetscores_application::operations::tournaments::move_competition::MoveCompetition;
use croquetscores_application::operations::tournaments::restore_competition::RestoreCompetition;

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
            competition_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the four, as `competitionActions.ts` has one, since they differ only in the
// command sent.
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
