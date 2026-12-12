//! A competition's games, recorded and corrected by asking (competitionGames.feature), as
//! `competitionGames.ts` answers it for the TypeScript site:
//!
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/games`, and
//! `POST /api/v1/tournaments/{id}/competitions/{competition}/games/{game}/correct`,
//!
//! with the tournament, the competition and the game each named by the part of its id after its
//! kind, so that each is one segment of the address. Each was at
//! `/api/site/tournaments/{id}/competitions/{competition}/games`, and is only here now. The rest of
//! what is done to a game is `competition_game_actions.rs`'s.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::add_game::{AddGame, GameRequest};
use croquetscores_application::operations::competitions::advantage_scores::{ScoresAsked, Typed};
use croquetscores_application::operations::competitions::correct_game::CorrectGame;
use serde_json::Value;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, changed, made};
use crate::help_search::trimmed_as_javascript_does;
use crate::request_body::text_of;
use crate::requested_at::RequestedAt;

/// A game's score added, as the score dialog sends it, its players by the part of their ids after
/// `competition-player/`, or a test's by their whole ids, and answered with the game's id. What was
/// left empty is left out, for the game to refuse.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_game(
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
    let added = mediator
        .send(AddGame::new(
            asked.writer,
            asked.tournament,
            format!("competition/{}", asked.segments.1),
            game_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}

/// A game's scores corrected, as the score dialog sends them, by the part of its id after `game/`,
/// and its players where they are sent, as adding a game sends them. A player not sent is the
/// game's own. A score left empty is left out, for the command to refuse.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn correct_game(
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
    let (_, competition, game) = &asked.segments;
    let corrected = mediator
        .send(CorrectGame::new(
            asked.writer,
            asked.tournament,
            format!("competition/{competition}"),
            format!("game/{game}"),
            game_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    changed(corrected, &asked.headers)
}

// A game as the score dialog sends it, as `competitionGames.ts` reads it for adding and correcting
// alike.
fn game_from(body: &Value) -> GameRequest {
    let player = |field: &str| game_player_of(&text_of(body, field));
    let score = |field: &str| Some(text_of(body, field)).filter(|said| !said.is_empty());
    GameRequest {
        winner: player("winner"),
        loser: player("loser"),
        scores: ScoresAsked {
            winner_score: score("winnerScore"),
            loser_score: score("loserScore"),
            winner_hoops: typed_of(body, "winnerHoops"),
            winner_target: typed_of(body, "winnerTarget"),
            loser_hoops: typed_of(body, "loserHoops"),
            loser_target: typed_of(body, "loserTarget"),
        },
    }
}

// A player of a game, as `gamePlayerOf` reads one: nothing where nothing was sent, a test's player
// by their whole id, and anybody else's by the part of their id in the competition after
// `competition-player/`.
fn game_player_of(said: &str) -> Option<String> {
    if said.is_empty() {
        None
    } else if said.starts_with("team-player/") {
        Some(said.to_owned())
    } else {
        Some(format!("competition-player/{said}"))
    }
}

// A side's hoops or target, as `typedOf` reads it: nothing where nothing was sent, a number as it
// was sent, text trimmed and nothing where that leaves none, and anything else not a number, for
// the game to refuse.
fn typed_of(body: &Value, field: &str) -> Option<Typed> {
    match body.get(field) {
        None | Some(Value::Null) => None,
        Some(Value::Number(number)) => Some(Typed::Number(number.as_f64().unwrap_or(f64::NAN))),
        Some(Value::String(written)) => {
            let typed = trimmed_as_javascript_does(written);
            (!typed.is_empty()).then(|| Typed::Text(typed.to_owned()))
        }
        Some(_) => Some(Typed::Number(f64::NAN)),
    }
}
