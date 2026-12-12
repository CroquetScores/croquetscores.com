//! A competition's players, entered by asking (competitionPlayers.feature), as
//! `competitionPlayers.ts` answers it for the TypeScript site:
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/players`, with the tournament and the
//! competition each named by the part of its id after its kind, so that each is one segment of the
//! address. It was at `/api/site/tournaments/{id}/competitions/{competition}/players`, and is only
//! here now. Entering several at once is not: the website's own dialog asks for it at `/api/site`
//! (api/site/competitions.rs).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::enter_player::EnterPlayer;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::request_body::text_of;
use crate::requested_at::RequestedAt;

/// One of the tournament's players entered, by the part of their id after `tournament-player/`, as
/// whoever the request is for enters one, and answered with their id in the competition.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn enter_player(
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
    let entered = mediator
        .send(EnterPlayer::new(
            asked.writer,
            asked.tournament,
            format!("competition/{}", asked.segments.1),
            format!("tournament-player/{}", text_of(&asked.said, "player")),
            requested_at.moment(),
        ))
        .await;
    made(entered.map(|id| id.value().to_owned()), &asked.headers)
}
