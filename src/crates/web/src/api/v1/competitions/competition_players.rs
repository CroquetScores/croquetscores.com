//! A competition's players, entered by asking (`competition_players.feature`): `POST
//! /api/v1/tournaments/{id}/competitions/{competition}/players`, with the tournament and the
//! competition each named by the part of its id after its kind, so that each is one segment of the
//! address. It was at `/api/site/tournaments/{id}/competitions/{competition}/players`, and is only
//! here now. Entering several at once is not: the website's own dialog asks for it at `/api/site`
//! (api/site/competitions.rs).
//!
//! A bye is entered by sending the tournament player whose every digit is 0. Either may be sent with
//! `place`, the place in the competition's order to enter them in, the first being 1.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::enter_player::EnterPlayer;
use serde_json::Value;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::api::v1::{refusal, with_headers};
use crate::requests::body::text_of;
use crate::requests::requested_at::RequestedAt;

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
    // Judged after whose the change is, so that a caller who may not make the change is refused
    // as one whatever place they sent.
    let Ok(place) = place_of(&asked.said) else {
        return with_headers(
            refusal(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Request.Invalid",
                "A place is a whole number from 1.",
                Some("place"),
            ),
            &asked.headers,
        );
    };
    let entered = mediator
        .send(
            EnterPlayer::new(
                asked.writer,
                asked.tournament,
                format!("competition/{}", asked.segments.1),
                format!("tournament-player/{}", text_of(&asked.said, "player")),
                requested_at.moment(),
            )
            .in_place(place),
        )
        .await;
    made(entered.map(|id| id.value().to_owned()), &asked.headers)
}

// The place `said` asks for: nothing where it names none, and refused where it is anything but a
// whole number from 1, written as a number. Read strictly, since a place taken for some other
// place would put the player where nobody asked, and there is no place before the first.
fn place_of(said: &Value) -> Result<Option<i64>, ()> {
    match said.get("place") {
        None | Some(Value::Null) => Ok(None),
        Some(place) => place
            .as_i64()
            .filter(|place| *place >= 1)
            .map(Some)
            .ok_or(()),
    }
}
