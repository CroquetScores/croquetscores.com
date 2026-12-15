//! A tournament's teams, their players and their tests, as a manager corrects them, and the name
//! the world rankings know a team's player by, as a manager or a world ranking officer changes it
//! (`tournament_teams.feature`). Listing the teams and their players is `api/site.rs`'s.
//!
//! A tournament, a team, a player and a test are named in the address by the part of their ids
//! after the slash. Who may change what is the tournament's to decide.
//!
//! A test changed to Advantage where the website does not offer Advantage Golf Croquet is refused
//! before it is changed, and one already Advantage may still be changed (advantage.feature), as a
//! competition is (competitions.rs).

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::put;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingName;
use croquetscores_application::operations::tournaments::update_team::UpdateTeam;
use croquetscores_application::operations::tournaments::update_team_player::UpdateTeamPlayer;
use croquetscores_application::operations::tournaments::update_test::UpdateTest;

use super::{advantage_not_offered, done, said_by};
use crate::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::errors::{Failed, not_there};
use crate::request_body::{
    team_from, team_player_from, test_from, text_of, world_ranking_player_id_of,
};
use crate::requested_at::RequestedAt;

/// The router given, with the routes that change a tournament's teams, their players and their
/// tests on it, a test changed to Advantage refused where `advantage` says it is not offered.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_teams(
    router: Router<Arc<Mediator>>,
    advantage: AdvantageOffered,
) -> Router<Arc<Mediator>> {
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
            put(
                move |mediator: State<Arc<Mediator>>,
                      ids: Path<(String, String)>,
                      requested_at: RequestedAt,
                      request: Request| {
                    update_test(mediator, ids, advantage, requested_at, request)
                },
            )
            .fallback(|| async { not_there() }),
        )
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
            team_from(&said),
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
            team_player_from(&said),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A team's player's world ranking name changed alone, as a world ranking officer changes it, tied
// to the world ranking player it was chosen as, where it was.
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
        .send(
            ChangeTeamPlayerWorldRankingName::new(
                reader,
                format!("tournament/{id}"),
                format!("team/{team}"),
                format!("team-player/{player}"),
                text_of(&said, "worldRankingName"),
                requested_at.moment(),
            )
            .tied_to(world_ranking_player_id_of(&said)),
        )
        .await?;
    Ok(done())
}

// A test corrected, by the part of its id after `competition/`.
async fn update_test(
    State(mediator): State<Arc<Mediator>>,
    Path((id, test)): Path<(String, String)>,
    advantage: AdvantageOffered,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let offered = advantage.to(request.extensions());
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    let (tournament, test) = (format!("tournament/{id}"), format!("competition/{test}"));
    if makes_advantage_not_offered(&mediator, offered, &said, &reader, &tournament, Some(&test))
        .await?
    {
        return Ok(advantage_not_offered());
    }
    mediator
        .send(UpdateTest::new(
            reader,
            tournament,
            test,
            test_from(&said),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}
