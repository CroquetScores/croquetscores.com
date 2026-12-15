//! What is done to one of a competition's players by asking, with no more said than which
//! (`competition_player_actions.feature`):
//!
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/{action}`
//!
//! with the tournament, the competition and the player each named by the part of its id after its
//! kind, so that each is one segment of the address. Each was at
//! `/api/site/tournaments/{id}/competitions/{competition}/players/{player}`, and is only here now.
//!
//! Every bye has the same id, so a bye is named by its order too, as `?order=` in the address.
//!
//! `move` puts the player or the bye in the place `?place=` names, the first being 1, counting every
//! entry in the competition's order, byes and withdrawn players among them, as the players of a
//! competition are read (`competition.rs`). It is the same command as up and down, with the way to
//! move `to`, so that an order is worked out one way however far a player is moved.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayer;
use croquetscores_application::operations::competitions::remove_player::RemovePlayer;
use croquetscores_application::operations::competitions::reverse_withdrawal::ReverseWithdrawal;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayer;
use url::form_urlencoded;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::api::v1::{refusal, with_headers};
use crate::requested_at::RequestedAt;

/// What is done to a competition's player, by the last segment of its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionPlayerAction {
    /// Moved a place up.
    Up,
    /// Moved a place down.
    Down,
    /// Moved straight to the place `?place=` names.
    Move,
    /// Withdrawn from the competition.
    Withdraw,
    /// Taken back into the competition, as a withdrawal is reversed.
    Unwithdraw,
    /// Taken out of the competition.
    Remove,
}

impl CompetitionPlayerAction {
    /// Every action, each with the last segment of its address.
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Up, "up"),
        (Self::Down, "down"),
        (Self::Move, "move"),
        (Self::Withdraw, "withdraw"),
        (Self::Unwithdraw, "unwithdraw"),
        (Self::Remove, "remove"),
    ];
}

/// The route at which `action` is done.
pub fn doing(action: CompetitionPlayerAction) -> MethodRouter<Arc<Mediator>> {
    post(
        move |mediator: State<Arc<Mediator>>,
              allowances: Extension<Arc<Allowances>>,
              requested_at: RequestedAt,
              ids: Result<Path<(String, String, String)>, PathRejection>,
              request: Request| {
            player_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the six, since they differ only in the command sent.
async fn player_changed(
    action: CompetitionPlayerAction,
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let orders = request
        .uri()
        .query()
        .map_or_default(|query| named_in(query, "order"));
    let places = request
        .uri()
        .query()
        .map_or_default(|query| named_in(query, "place"));
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    // Judged after whose the change is, so that a caller who may not make the change is refused
    // as one whatever order they sent.
    let Ok(bye_order) = bye_order_of(&orders) else {
        return invalid(
            "The order of a bye is a whole number.",
            "order",
            &asked.headers,
        );
    };
    let Ok(place) = place_for(action, &places) else {
        return invalid("A place is a whole number from 1.", "place", &asked.headers);
    };
    let (writer, tournament, at) = (asked.writer, asked.tournament, requested_at.moment());
    let (_, competition, player) = &asked.segments;
    let (competition, player) = (
        format!("competition/{competition}"),
        format!("competition-player/{player}"),
    );
    let sent = match action {
        CompetitionPlayerAction::Up
        | CompetitionPlayerAction::Down
        | CompetitionPlayerAction::Move => {
            let direction = match action {
                CompetitionPlayerAction::Up => "up",
                CompetitionPlayerAction::Down => "down",
                _ => "to",
            };
            mediator
                .send(
                    MoveCompetitionPlayer::new(
                        writer,
                        tournament,
                        competition,
                        player,
                        direction,
                        bye_order,
                        at,
                    )
                    .to_place(place),
                )
                .await
        }
        CompetitionPlayerAction::Withdraw => {
            mediator
                .send(WithdrawPlayer::new(
                    writer,
                    tournament,
                    competition,
                    player,
                    at,
                ))
                .await
        }
        CompetitionPlayerAction::Unwithdraw => {
            mediator
                .send(ReverseWithdrawal::new(
                    writer,
                    tournament,
                    competition,
                    player,
                    at,
                ))
                .await
        }
        CompetitionPlayerAction::Remove => {
            mediator
                .send(RemovePlayer::new(
                    writer,
                    tournament,
                    competition,
                    player,
                    bye_order,
                    at,
                ))
                .await
        }
    };
    changed(sent, &asked.headers)
}

// The request refused as invalid for what `field` says, with the headers its answer carries.
fn invalid(message: &str, field: &str, headers: &HeaderMap) -> Response {
    with_headers(
        refusal(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Request.Invalid",
            message,
            Some(field),
        ),
        headers,
    )
}

// The place `action` puts a player in. Only a move reads a place, and it has to have one: up and
// down are a place either way.
fn place_for(action: CompetitionPlayerAction, places: &[String]) -> Result<Option<i64>, ()> {
    if action != CompetitionPlayerAction::Move {
        return Ok(None);
    }
    match place_of(places) {
        Ok(Some(place)) => Ok(Some(place)),
        _ => Err(()),
    }
}

// Every value the query gives `field`, as written, decoded as a query is. Nothing where it names
// none.
fn named_in(query: &str, field: &str) -> Vec<String> {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| name == field)
        .map(|(_, value)| value.into_owned())
        .collect()
}

// The place `places` names: nothing where none is given, and refused where what is given is
// anything but one whole number from 1 written in digits alone, for the reasons a bye's order is
// read strictly. A place of 0 is no place, since the first is 1, so it is refused with the rest
// rather than left for the competition to find it has no such place.
fn place_of(places: &[String]) -> Result<Option<i64>, ()> {
    match places {
        [] => Ok(None),
        [place] if !place.is_empty() && place.bytes().all(|byte| byte.is_ascii_digit()) => place
            .parse::<i64>()
            .ok()
            .filter(|place| *place >= 1)
            .map(Some)
            .ok_or(()),
        _ => Err(()),
    }
}

// The order of a bye `orders` names: nothing where none is given, and refused where what is given
// is anything but one whole number written in digits alone. Read strictly, since a word, an empty
// order or a fraction taken for some other order would move or remove a bye never named, and an
// order given twice is a list, which no whole number is. What is accepted is read as JavaScript's
// `Number` reads it, the nearest number a double holds, so that an order of more digits than that
// holds exactly names the bye it has always named, and one past what an order can be is the
// largest there is, which no bye has: the cast saturates.
#[expect(
    clippy::cast_possible_truncation,
    reason = "one past what an order can be saturates to the largest, which no bye has"
)]
fn bye_order_of(orders: &[String]) -> Result<Option<i64>, ()> {
    match orders {
        [] => Ok(None),
        [order] if !order.is_empty() && order.bytes().all(|byte| byte.is_ascii_digit()) => {
            Ok(order.parse::<f64>().ok().map(|read| read as i64))
        }
        _ => Err(()),
    }
}
