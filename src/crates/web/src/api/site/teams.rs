//! The name the world rankings know a team's player by, as a manager or a world ranking officer
//! changes it (`tournament_teams.feature`). A tournament, a team and a player are named in the
//! address by the part of their ids after the slash. Who may change it is the tournament's to
//! decide.
//!
//! Listing and correcting a tournament's teams and their players, and correcting a test, are
//! through `/api/v1` (`teams_corrected.rs`). This stays here since a world ranking officer may
//! change it, which is a role of the website's and not a part in the tournament that a key is
//! judged by.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::put;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_teams::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingName;

use super::{done, said_by};
use crate::requests::body::{text_of, world_ranking_player_id_of};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};

/// The router given, with the route that changes the name the world rankings know a team's player
/// by on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_teams(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router.route(
        "/api/site/tournaments/{id}/teams/{team}/players/{player}/world-ranking-name",
        put(change_world_ranking_name).fallback(|| async { not_there() }),
    )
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
