//! `GET /api/v1/ac/world-ranking-players/{id}/games` and the same at `/gc/`: the games a world
//! ranking player has played, for apps (`ac/world-ranking-player-games/worldRankingPlayerGames.feature`
//! and its golf croquet twin in `gc/`), as `worldRankingPlayerGames.ts` answers them for the
//! TypeScript site. Asked and answered as the list of the players is (`world_ranking_players.rs`), so
//! that an app that reads one reads the other.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::world_rankings::world_ranking_player_games_for_apps::{
    WorldRankingPlayerGamesForApps, WorldRankingPlayerGamesForAppsPage,
};
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::tournaments::{MOST_ASKED, asked_in, is_whole_number, moment_of, number_of};
use crate::api::v1::world_ranking_players::code_of;
use crate::api::v1::{admitted, refusal, with_headers};
use crate::errors::Failed;

// The code the games of a sport's players answer with, so that an app is told which of the two
// lists it asked. A player not found is answered with the code of the players' list instead.
const fn games_code_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "WorldRankingPlayerGames",
        WorldRankingSport::GolfCroquet => "GolfCroquetWorldRankingPlayerGames",
    }
}

// A refusal as the API answers it: its status, its code after the code of the list it is of, the
// field it is about where it is about one, and a sentence.
struct Refusal {
    status: StatusCode,
    code: &'static str,
    of_players: bool,
    field: Option<&'static str>,
    message: &'static str,
}

// Every refusal the application makes, by its code, and what the API answers it with, written
// once.
fn answered_as(refused: &str) -> Option<Refusal> {
    let bad = |code, field, message| Refusal {
        status: StatusCode::BAD_REQUEST,
        code,
        of_players: false,
        field: Some(field),
        message,
    };
    Some(match refused {
        "WorldRankingPlayerGamesForApps.PageNotWhole" => bad(
            "PageNotWhole",
            "page",
            "The page is a whole number, from 1.",
        ),
        "WorldRankingPlayerGamesForApps.PageOutOfRange" => {
            bad("PageOutOfRange", "page", "The first page is page 1.")
        }
        "WorldRankingPlayerGamesForApps.PageSizeNotWhole" => bad(
            "PageSizeNotWhole",
            "pageSize",
            "The page size is a whole number, up to 100.",
        ),
        "WorldRankingPlayerGamesForApps.PageSizeOutOfRange" => bad(
            "PageSizeOutOfRange",
            "pageSize",
            "A page holds at least one game.",
        ),
        "WorldRankingPlayerGamesForApps.PlayerNotFound" => Refusal {
            status: StatusCode::NOT_FOUND,
            code: "NotFound",
            of_players: true,
            field: None,
            message: "There is no such world ranking player.",
        },
        _ => return None,
    })
}

fn refused_as(sport: WorldRankingSport, refused: &str) -> Response {
    let Refusal {
        status,
        code,
        of_players,
        field,
        message,
    } = answered_as(refused).expect("Only a refusal in the table is answered by it.");
    let list = if of_players {
        code_of(sport)
    } else {
        games_code_of(sport)
    };
    refusal(status, &format!("{list}.{code}"), message, field)
}

/// The games of an association croquet player.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says. Otherwise never in practice: only a refusal
/// the API's table of them names is answered by it.
pub async fn association_croquet(
    state: State<Arc<Mediator>>,
    allowances: Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    games(
        WorldRankingSport::AssociationCroquet,
        state,
        allowances,
        id,
        request,
    )
    .await
}

/// The games of a golf croquet player.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says. Otherwise never in practice: only a refusal
/// the API's table of them names is answered by it.
pub async fn golf_croquet(
    state: State<Arc<Mediator>>,
    allowances: Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    games(
        WorldRankingSport::GolfCroquet,
        state,
        allowances,
        id,
        request,
    )
    .await
}

// The games of the player named by the part of their id after the sport's kind, a page at a time. A
// key that was sent and does not work is refused, and having none is not, as the list of the
// players has it.
async fn games(
    sport: WorldRankingSport,
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match admitted(&mediator, &allowances, &mut parts, Asks::Read).await {
            Ok(admitted) => admitted,
            Err(refused) => return refused,
        };
    // An address whose id could not be read is answered as axum answers one, once it is counted.
    let player_id = match id {
        Ok(Path(id)) => format!("{}-world-ranking-id/{id}", sport.code()),
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let asked = asked_in(parts.uri.query());
    let answer = match asked_of(sport, player_id, &asked) {
        Err(refused) => refused,
        Ok(query) => match mediator.query(query).await {
            // By its mark alone, as the list of the players is.
            Ok(page) => send_conditionally(&parts.headers, said(&page), page.changed_at),
            Err(failure) => match failure.downcast_ref::<Refused>().map(Refused::code) {
                Some(code) if answered_as(code).is_some() => refused_as(sport, code),
                _ => Failed(failure).into_response(),
            },
        },
    };
    with_headers(answer, &headers)
}

// The query `asked` makes of the games of `player_id`, or the answer that refuses it, each checked
// in the order the TypeScript site checks them.
fn asked_of(
    sport: WorldRankingSport,
    player_id: String,
    asked: &HashMap<String, String>,
) -> Result<WorldRankingPlayerGamesForApps, Response> {
    let field = |name: &str| asked.get(name).map(String::as_str);
    let changed_since = match field("changedSince") {
        None => None,
        Some(written) => Some(moment_of(written).ok_or_else(|| {
            refusal(
                StatusCode::BAD_REQUEST,
                &format!("{}.ChangedSinceNotAMoment", games_code_of(sport)),
                "changedSince is a moment, written as 2026-03-01T10:00:00Z.",
                Some("changedSince"),
            )
        })?),
    };
    let page = field("page");
    if page.is_some_and(|page| !is_whole_number(page)) {
        return Err(refused_as(
            sport,
            "WorldRankingPlayerGamesForApps.PageNotWhole",
        ));
    }
    let page_size = field("pageSize");
    if page_size.is_some_and(|size| !is_whole_number(size)) {
        return Err(refused_as(
            sport,
            "WorldRankingPlayerGamesForApps.PageSizeNotWhole",
        ));
    }
    Ok(WorldRankingPlayerGamesForApps {
        sport,
        player_id,
        changed_since,
        page: page.map_or(1.0, number_of),
        page_size: page_size.map_or(MOST_ASKED, number_of),
    })
}

// The page as the API says it, each game with a mark of its own.
fn said(page: &WorldRankingPlayerGamesForAppsPage) -> String {
    let games: Vec<String> = page
        .games
        .iter()
        .map(|each| {
            marked(&[
                ("id", text(&each.id)),
                ("tournamentId", text(&each.tournament_id)),
                ("competitionId", text(&each.competition_id)),
                ("won", each.won.to_string()),
                ("score", text(&each.score)),
                ("opponentScore", text(&each.opponent_score)),
                ("opponentId", or_null(each.opponent_id.as_deref().map(text))),
                ("opponentName", text(&each.opponent_name)),
                ("drawn", each.drawn.to_string()),
                ("archived", each.archived.to_string()),
                ("withdrawn", each.withdrawn.to_string()),
                (
                    "addedAt",
                    or_null(each.added_at.map(|at| text(&at.to_iso_string()))),
                ),
                ("changedAt", text(&each.changed_at.to_iso_string())),
            ])
        })
        .collect();
    object(&[
        ("games", format!("[{}]", games.join(","))),
        ("total", page.total.to_string()),
        ("page", page.page.to_string()),
        ("pageSize", page.page_size.to_string()),
        ("next", or_null(page.next.map(|next| next.to_string()))),
    ])
}
