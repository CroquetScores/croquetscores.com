//! A tournament's teams, their players and their tests, as a manager corrects them, and the name
//! the world rankings know a team's player by, as a manager or a world ranking officer changes it
//! (tournamentTeams.feature). Ported from the routes of `src/web/api/site/index.ts` beneath
//! `/tournaments/:id/teams` and `/tests`. Listing the teams and their players is `api/site.rs`'s.
//!
//! A tournament, a team, a player and a test are named in the address by the part of their ids
//! after the slash. Who may change what is the tournament's to decide, as on the TypeScript site.
//!
//! The TypeScript site refuses a test said to be Advantage where the website does not offer it,
//! before it is changed. That comes with advantage.feature, which says it, with the same refusal
//! for a competition.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use axum::routing::put;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_team::TeamRequest;
use croquetscores_application::operations::tournaments::add_team_player::TeamPlayerRequest;
use croquetscores_application::operations::tournaments::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingName;
use croquetscores_application::operations::tournaments::test_operations::TestRequest;
use croquetscores_application::operations::tournaments::update_team::UpdateTeam;
use croquetscores_application::operations::tournaments::update_team_player::UpdateTeamPlayer;
use croquetscores_application::operations::tournaments::update_test::UpdateTest;
use serde_json::Value;

use super::signed_in_or_refused;
use crate::errors::{Failed, not_there};
use crate::request_body::{number_of, rules_of, said_in, text_of};
use crate::requested_at::RequestedAt;

/// The router given, with the routes that change a tournament's teams, their players and their
/// tests on it.
pub fn register_teams(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router
        .route(
            "/api/site/tournaments/{id}/teams/{team}",
            put(update_team).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/teams/{team}/players/{player}",
            put(update_team_player).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/teams/{team}/players/{player}/world-ranking-name",
            put(change_world_ranking_name).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/tests/{test}",
            put(update_test).fallback(|| async { not_there() }),
        )
}

// What is answered for a change that has nothing to say: no body, and nothing to keep.
fn done() -> Response {
    (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response()
}

// What is left empty is not said, as `requestBody.ts` reads what a dialog sends.
fn unless_empty(body: &Value, field: &str) -> Option<String> {
    Some(text_of(body, field)).filter(|text| !text.is_empty())
}

// The body, read before the reader is asked, as Fastify reads it before any handler, and the
// account the reader is signed in to, or the answer that refuses them.
async fn said_by(request: Request) -> Result<Result<(Value, String), Response>, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    Ok(signed_in_or_refused(&parts.extensions).map(|reader| (said, reader.value().to_owned())))
}

// A team corrected, by the part of its id after `team/`, as `teamFrom` reads the dialog.
async fn update_team(
    State(mediator): State<Arc<Mediator>>,
    Path((id, team)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(UpdateTeam::new(
            reader,
            format!("tournament/{id}"),
            format!("team/{team}"),
            TeamRequest {
                name: text_of(&said, "name"),
                short_name: text_of(&said, "shortName"),
                flag: unless_empty(&said, "flag"),
            },
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A team's player corrected, by the part of their id after `team-player/`, as `teamPlayerFrom`
// reads the dialog.
async fn update_team_player(
    State(mediator): State<Arc<Mediator>>,
    Path((id, team, player)): Path<(String, String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(UpdateTeamPlayer::new(
            reader,
            format!("tournament/{id}"),
            format!("team/{team}"),
            format!("team-player/{player}"),
            TeamPlayerRequest {
                name: text_of(&said, "name"),
                world_ranking_name: unless_empty(&said, "worldRankingName"),
            },
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A team's player's world ranking name changed alone, as a world ranking officer changes it.
async fn change_world_ranking_name(
    State(mediator): State<Arc<Mediator>>,
    Path((id, team, player)): Path<(String, String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(ChangeTeamPlayerWorldRankingName::new(
            reader,
            format!("tournament/{id}"),
            format!("team/{team}"),
            format!("team-player/{player}"),
            text_of(&said, "worldRankingName"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// What a test is to be, as the test dialog sends it and `testFrom` reads it: its teams by the part
// of their ids after `team/`, nothing where none was chosen, and its rules as a competition's are.
fn test_from(body: &Value) -> TestRequest {
    let team = |field: &str| unless_empty(body, field).map(|said| format!("team/{said}"));
    TestRequest {
        first_team: team("firstTeam"),
        second_team: team("secondTeam"),
        starts: text_of(body, "starts"),
        finishes: text_of(body, "finishes"),
        expected_matches: number_of(body, "expectedMatches"),
        best_of: number_of(body, "bestOf"),
        group: Some(text_of(body, "group")),
        rules: rules_of(body),
    }
}

// A test corrected, by the part of its id after `competition/`.
async fn update_test(
    State(mediator): State<Arc<Mediator>>,
    Path((id, test)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(UpdateTest::new(
            reader,
            format!("tournament/{id}"),
            format!("competition/{test}"),
            test_from(&said),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}
