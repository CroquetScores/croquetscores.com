//! A tournament's players, as its manager adds, pairs and corrects them, and as a world ranking
//! officer changes their world ranking names (tournamentPlayers.feature). Ported from the
//! routes of `src/web/api/site/index.ts` beneath `/tournaments/:id/players` and `/pairs`.
//!
//! A tournament is named in the address by the part of its id after the slash, and a player by the
//! part of theirs after `tournament-player/`. Who may do what is the tournament's to decide, as on
//! the TypeScript site.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use axum::routing::{post, put};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_pair::AddPair;
use croquetscores_application::operations::tournaments::add_player::PlayerRequest;
use croquetscores_application::operations::tournaments::add_players::AddPlayers;
use croquetscores_application::operations::tournaments::change_player_world_ranking_name::ChangePlayerWorldRankingName;
use croquetscores_application::operations::tournaments::update_player::UpdatePlayer;
use serde_json::{Value, json};

use super::{not_to_keep, signed_in_or_refused};
use crate::errors::{Failed, not_there};
use crate::request_body::{said_in, text_of};
use crate::requested_at::RequestedAt;

/// The router given, with the routes that change a tournament's players on it. Listing them is
/// `api/site.rs`'s, with the lists of its teams.
pub fn register_players(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router
        .route(
            "/api/site/tournaments/{id}/players/many",
            post(add_players).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/pairs",
            post(add_pair).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/players/{player}",
            put(update_player).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/players/{player}/world-ranking-name",
            put(change_world_ranking_name).fallback(|| async { not_there() }),
        )
}

// What is answered for a change that has nothing to say: no body, and nothing to keep.
fn done() -> Response {
    (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response()
}

// Whatever is not a list of text is as good as nothing written, and is refused as that is, as
// `index.ts` reads it.
fn texts(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|each| {
            each.iter()
                .map(|one| one.as_str().unwrap_or_default().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

// Several players added at once, all or none, in the order they are sent, as the players dialog
// sends them: the fields named, and each player's values. Answered with their ids in that order.
// The body is read before the reader is asked, as Fastify reads it before any handler.
async fn add_players(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let rows = said
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(|row| texts(Some(row))).collect())
        .unwrap_or_default();
    let added = mediator
        .send(AddPlayers::new(
            reader.value(),
            format!("tournament/{id}"),
            texts(said.get("fields")),
            rows,
            requested_at.moment(),
        ))
        .await?;
    let ids: Vec<&str> = added.iter().map(|id| id.value()).collect();
    Ok(not_to_keep(StatusCode::CREATED, &json!({ "ids": ids })))
}

// A doubles pair made of two of the tournament's players, by the parts of their ids after
// `tournament-player/`, and answered with the pair's id, which is a player's, and its name.
async fn add_pair(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let made = mediator
        .send(AddPair::new(
            reader.value(),
            format!("tournament/{id}"),
            format!("tournament-player/{}", text_of(&said, "first")),
            format!("tournament-player/{}", text_of(&said, "second")),
            requested_at.moment(),
        ))
        .await?;
    Ok(not_to_keep(
        StatusCode::CREATED,
        &json!({ "id": made.id.value(), "name": made.name }),
    ))
}

// What a player is to be, as the player dialog sends it: what is left empty is not said, as
// `playerFrom` reads it.
fn player_from(body: &Value) -> PlayerRequest {
    let unless_empty = |field: &str| Some(text_of(body, field)).filter(|text| !text.is_empty());
    PlayerRequest {
        name: text_of(body, "name"),
        representing: unless_empty("representing"),
        handicap: unless_empty("handicap"),
        flag: unless_empty("flag"),
        world_ranking_name: unless_empty("worldRankingName"),
    }
}

// A player corrected, by the part of their id after `tournament-player/`.
async fn update_player(
    State(mediator): State<Arc<Mediator>>,
    Path((id, player)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(UpdatePlayer::new(
            reader.value(),
            format!("tournament/{id}"),
            format!("tournament-player/{player}"),
            player_from(&said),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A player's world ranking name changed alone, as a world ranking officer changes it.
async fn change_world_ranking_name(
    State(mediator): State<Arc<Mediator>>,
    Path((id, player)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(ChangePlayerWorldRankingName::new(
            reader.value(),
            format!("tournament/{id}"),
            format!("tournament-player/{player}"),
            text_of(&said, "worldRankingName"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}
