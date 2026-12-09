//! What is done to one of a competition's games by asking, with no more said than which
//! (competitionGameActions.feature), as `competitionGameActions.ts` answers it for the TypeScript
//! site:
//!
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/{action}`
//!
//! with the tournament, the competition and the game each named by the part of its id after its
//! kind, so that each is one segment of the address. Each was at
//! `/api/site/tournaments/{id}/competitions/{competition}/games/{game}`, and is only here now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::{MethodRouter, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::archive_game::ArchiveGame;
use croquetscores_application::operations::competitions::move_game::MoveGame;
use croquetscores_application::operations::competitions::restore_game::RestoreGame;
use croquetscores_application::operations::competitions::reverse_game_withdrawal::ReverseGameWithdrawal;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGame;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed};
use crate::requested_at::RequestedAt;

/// What is done to a competition's game, by the last segment of its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    /// A test's score moved a place up.
    Up,
    /// A test's score moved a place down.
    Down,
    /// Set aside.
    Archive,
    /// Brought back.
    Restore,
    /// Withdrawn, so that it counts for nothing.
    Withdraw,
    /// Taken back into the competition, as a player's withdrawal is reversed.
    Unwithdraw,
}

impl GameAction {
    /// Every action, each with the last segment of its address.
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Up, "up"),
        (Self::Down, "down"),
        (Self::Archive, "archive"),
        (Self::Restore, "restore"),
        (Self::Withdraw, "withdraw"),
        (Self::Unwithdraw, "unwithdraw"),
    ];
}

/// The route at which `action` is done.
pub fn doing(action: GameAction) -> MethodRouter<Arc<Mediator>> {
    post(
        move |mediator: State<Arc<Mediator>>,
              allowances: Extension<Arc<Allowances>>,
              requested_at: RequestedAt,
              ids: Result<Path<(String, String, String)>, PathRejection>,
              request: Request| {
            game_changed(action, mediator, allowances, requested_at, ids, request)
        },
    )
}

// One handler for the six, where `competitionGameActions.ts` has one for moving and one for the
// rest, since here too they differ only in the command sent.
async fn game_changed(
    action: GameAction,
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
    let (_, competition, game) = &asked.segments;
    let (competition, game) = (format!("competition/{competition}"), format!("game/{game}"));
    let sent = match action {
        GameAction::Up => {
            mediator
                .send(MoveGame::new(
                    writer,
                    tournament,
                    competition,
                    game,
                    "up",
                    at,
                ))
                .await
        }
        GameAction::Down => {
            mediator
                .send(MoveGame::new(
                    writer,
                    tournament,
                    competition,
                    game,
                    "down",
                    at,
                ))
                .await
        }
        GameAction::Archive => {
            mediator
                .send(ArchiveGame::new(writer, tournament, competition, game, at))
                .await
        }
        GameAction::Restore => {
            mediator
                .send(RestoreGame::new(writer, tournament, competition, game, at))
                .await
        }
        GameAction::Withdraw => {
            mediator
                .send(WithdrawGame::new(writer, tournament, competition, game, at))
                .await
        }
        GameAction::Unwithdraw => {
            mediator
                .send(ReverseGameWithdrawal::new(
                    writer,
                    tournament,
                    competition,
                    game,
                    at,
                ))
                .await
        }
    };
    changed(sent, &asked.headers)
}
