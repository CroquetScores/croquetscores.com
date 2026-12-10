//! What is done to one of a competition's players by asking, with no more said than which
//! (competitionPlayerActions.feature), as `competitionPlayerActions.ts` answers it for the
//! TypeScript site:
//!
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/{action}`
//!
//! with the tournament, the competition and the player each named by the part of its id after its
//! kind, so that each is one segment of the address. Each was at
//! `/api/site/tournaments/{id}/competitions/{competition}/players/{player}`, and is only here now.
//!
//! Every bye has the same id, so a bye is named by its order too, as `?order=` in the address.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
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
    /// Withdrawn from the competition.
    Withdraw,
    /// Taken back into the competition, as a withdrawal is reversed.
    Unwithdraw,
    /// Taken out of the competition.
    Remove,
}

impl CompetitionPlayerAction {
    /// Every action, each with the last segment of its address.
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Up, "up"),
        (Self::Down, "down"),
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

// One handler for the five, as `competitionPlayerActions.ts` has one, since they differ only in
// the command sent.
async fn player_changed(
    action: CompetitionPlayerAction,
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let orders = request.uri().query().map(orders_in).unwrap_or_default();
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    // Judged after whose the change is, as the TypeScript judges it, so that a caller who may not
    // make the change is refused as one whatever order they sent.
    let bye_order = match bye_order_of(&orders) {
        Ok(order) => order,
        Err(()) => {
            return with_headers(
                refusal(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Request.Invalid",
                    "The order of a bye is a whole number.",
                    Some("order"),
                ),
                &asked.headers,
            );
        }
    };
    let (writer, tournament, at) = (asked.writer, asked.tournament, requested_at.moment());
    let (_, competition, player) = &asked.segments;
    let (competition, player) = (
        format!("competition/{competition}"),
        format!("competition-player/{player}"),
    );
    let sent = match action {
        CompetitionPlayerAction::Up | CompetitionPlayerAction::Down => {
            let direction = if action == CompetitionPlayerAction::Up {
                "up"
            } else {
                "down"
            };
            mediator
                .send(MoveCompetitionPlayer::new(
                    writer,
                    tournament,
                    competition,
                    player,
                    direction,
                    bye_order,
                    at,
                ))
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

// Every `order` the query names, as written, decoded as Fastify decodes a query. Nothing where it
// names none.
fn orders_in(query: &str) -> Vec<String> {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| name == "order")
        .map(|(_, value)| value.into_owned())
        .collect()
}

// The order of a bye `orders` names: nothing where none is given, and refused where what is given
// is anything but one whole number written in digits alone. Read strictly, as the TypeScript reads
// it, since a word, an empty order or a fraction taken for some other order would move or remove a
// bye never named, and Fastify reads an order given twice as a list, which no whole number is.
// What is accepted is read as JavaScript's `Number` reads it, the nearest number a double holds,
// so that an order of more digits than that holds exactly names the bye it names in the
// TypeScript, and one past what an order can be is the largest there is, which no bye has: the
// cast saturates.
#[allow(clippy::cast_possible_truncation)]
fn bye_order_of(orders: &[String]) -> Result<Option<i64>, ()> {
    match orders {
        [] => Ok(None),
        [order] if !order.is_empty() && order.bytes().all(|byte| byte.is_ascii_digit()) => {
            Ok(order.parse::<f64>().ok().map(|read| read as i64))
        }
        _ => Err(()),
    }
}
