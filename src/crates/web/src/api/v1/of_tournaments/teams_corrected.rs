//! A tournament's teams and their players, listed and corrected, and a test corrected
//! (`teams_corrected.feature`): `GET /api/v1/tournaments/{id}/teams`, `GET
//! .../teams/{team}/players`, and `POST .../teams/{team}/correct`,
//! `.../teams/{team}/players/{player}/correct` and `.../tests/{test}/correct`. A tournament, a
//! team, a player and a test are named in the address by the part of their ids after the slash.
//!
//! Each was at `/api/site`, where a key did not stand in for the session, and is only here now. The
//! lists are answered to the tournament's managers alone, as `writer.rs` judges a read; the
//! corrections are asked for as every change is. Who may do what is the tournament's to decide.
//!
//! A test changed to Advantage where the website does not offer Advantage Golf Croquet is refused
//! before it is changed, and one already Advantage may still be changed (advantage.feature), as a
//! competition is (`competition_changes.rs`).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_competitions::update_test::UpdateTest;
use croquetscores_application::operations::tournaments::its_teams::players_of_team::PlayersOfTeam;
use croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::TeamsOfTournament;
use croquetscores_application::operations::tournaments::its_teams::update_team::UpdateTeam;
use croquetscores_application::operations::tournaments::its_teams::update_team_player::UpdateTeamPlayer;

use crate::api::v1::conditional::{object, text};
use crate::api::v1::of_competitions::add_competition::not_offered;
use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::reference::flags::flag_as_seen;
use crate::api::v1::with_headers;
use crate::api::v1::writer::{asked_to_change, asked_to_read, changed, read_for};
use crate::requests::body::{team_from, team_player_from, test_from};
use crate::requests::requested_at::RequestedAt;
use crate::serving::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::serving::assets::Assets;
use crate::serving::errors::Failed;

/// A tournament's teams, as its manager lists them, in the tournament's order, the archived among
/// them, each with the flag it flies as the reader sees it, last and only where it flies one.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn teams(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(assets): Extension<Arc<Assets>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let extensions = request.extensions().clone();
    let asked = match asked_to_read(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let listed = mediator
        .query(TeamsOfTournament {
            account: asked.reader,
            tournament: asked.tournament,
        })
        .await
        .map(|teams| {
            let listed: Vec<String> = teams
                .iter()
                .map(|team| {
                    let mut fields = vec![
                        ("id", text(&team.id)),
                        ("name", text(&team.name)),
                        ("shortName", text(&team.short_name)),
                        ("slug", text(&team.slug)),
                        ("archived", team.archived.to_string()),
                        ("inATest", team.in_a_test.to_string()),
                    ];
                    if let Some(flag) = team
                        .flag
                        .as_deref()
                        .and_then(|flag| flag_as_seen(&extensions, &assets, flag))
                    {
                        fields.push(("flag", flag));
                    }
                    object(&fields)
                })
                .collect();
            object(&[("teams", format!("[{}]", listed.join(",")))])
        });
    read_for(listed, &asked.headers)
}

/// A team's players, as its manager lists them, in the team's order, a world ranking name only
/// where the player has one and the world ranking player only where they are tied to one.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn team_players(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_read(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let listed = mediator
        .query(PlayersOfTeam {
            account: asked.reader,
            tournament: asked.tournament,
            team: format!("team/{}", asked.segments.1),
        })
        .await
        .map(|players| {
            let listed: Vec<String> = players
                .iter()
                .map(|player| {
                    let mut fields = vec![("id", text(&player.id)), ("name", text(&player.name))];
                    if let Some(name) = &player.world_ranking_name {
                        fields.push(("worldRankingName", text(name)));
                    }
                    if let Some(id) = &player.world_ranking_player_id {
                        fields.push(("worldRankingPlayerId", text(id)));
                    }
                    fields.push(("archived", player.archived.to_string()));
                    fields.push(("hasPlayed", player.has_played.to_string()));
                    object(&fields)
                })
                .collect();
            object(&[("players", format!("[{}]", listed.join(",")))])
        });
    read_for(listed, &asked.headers)
}

/// A team corrected, its name, short name and flag said again together, as the team dialog sends
/// them.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn correct_team(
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
    let sent = mediator
        .send(UpdateTeam::new(
            asked.writer,
            asked.tournament,
            format!("team/{}", asked.segments.1),
            team_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// A team's player corrected, by the part of their id after `team-player/`, as the dialog sends
/// them.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn correct_team_player(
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
    let sent = mediator
        .send(UpdateTeamPlayer::new(
            asked.writer,
            asked.tournament,
            format!("team/{}", asked.segments.1),
            format!("team-player/{}", asked.segments.2),
            team_player_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// A test corrected, by the part of its id after `competition/`, everything it is said again; one
/// made Advantage where the website does not offer it refused before it is changed.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn correct_test(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(advantage): Extension<AdvantageOffered>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let offered = advantage.to(request.extensions());
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let test = format!("competition/{}", asked.segments.1);
    match makes_advantage_not_offered(
        &mediator,
        offered,
        &asked.said,
        &asked.writer,
        &asked.tournament,
        Some(&test),
    )
    .await
    {
        Ok(false) => {}
        Ok(true) => return with_headers(not_offered(), &asked.headers),
        Err(failure) => return with_headers(Failed(failure).into_response(), &asked.headers),
    }
    let sent = mediator
        .send(UpdateTest::new(
            asked.writer,
            asked.tournament,
            test,
            test_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}
