//! `GET /api/v1/ac/world-ranking-players` and `GET /api/v1/gc/world-ranking-players`: the players
//! of a sport the world rankings know, for apps (`ac/world-ranking-players/worldRankingPlayers.feature`
//! and its golf croquet twin in `gc/`), as `worldRankingPlayers.ts` answers them for the TypeScript
//! site. Asked and answered as the tournaments' list is (tournaments.rs), so that an app that reads
//! one reads the other.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNames;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::{
    WorldRankingPlayersForApps, WorldRankingPlayersForAppsPage,
};
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally, text};
use crate::api::v1::hrefs::world_ranking_player_games_href;
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::tournaments::{MOST_ASKED, asked_in, is_whole_number, moment_of, number_of};
use crate::api::v1::{refusal, with_headers};
use crate::errors::Failed;
use crate::requested_at::RequestedAt;
use crate::site::website_of;

/// What a sport's list answers as, where the two differ: its own codes, so that an app is told
/// which of the two lists it asked, and what it is called in the log when its names could not be
/// refreshed.
#[must_use]
pub const fn code_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "WorldRankingPlayers",
        WorldRankingSport::GolfCroquet => "GolfCroquetWorldRankingPlayers",
    }
}

const fn said_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "association croquet",
        WorldRankingSport::GolfCroquet => "golf croquet",
    }
}

// Every refusal the application makes of what was asked, by its code, and what the API answers it
// with after the sport's code, written once, so that the route and the application cannot say
// different things of the same refusal.
fn answered_as(refused: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match refused {
        "WorldRankingPlayersForApps.PageNotWhole" => (
            "PageNotWhole",
            "page",
            "The page is a whole number, from 1.",
        ),
        "WorldRankingPlayersForApps.PageOutOfRange" => {
            ("PageOutOfRange", "page", "The first page is page 1.")
        }
        "WorldRankingPlayersForApps.PageSizeNotWhole" => (
            "PageSizeNotWhole",
            "pageSize",
            "The page size is a whole number, up to 100.",
        ),
        "WorldRankingPlayersForApps.PageSizeOutOfRange" => (
            "PageSizeOutOfRange",
            "pageSize",
            "A page holds at least one player.",
        ),
        _ => return None,
    })
}

fn refused_as(sport: WorldRankingSport, refused: &str) -> Response {
    let (code, field, message) =
        answered_as(refused).expect("Only a refusal in the table is answered by it.");
    refusal(
        StatusCode::BAD_REQUEST,
        &format!("{}.{code}", code_of(sport)),
        message,
        Some(field),
    )
}

/// Association croquet's players.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say. Otherwise never in practice: only a refusal
/// the API's table of them names is answered by it.
pub async fn association_croquet(
    state: State<Arc<Mediator>>,
    allowances: Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    players(
        WorldRankingSport::AssociationCroquet,
        state,
        allowances,
        requested_at,
        request,
    )
    .await
}

/// Golf croquet's players.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say. Otherwise never in practice: only a refusal
/// the API's table of them names is answered by it.
pub async fn golf_croquet(
    state: State<Arc<Mediator>>,
    allowances: Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    players(
        WorldRankingSport::GolfCroquet,
        state,
        allowances,
        requested_at,
        request,
    )
    .await
}

// A sport's players, a page at a time. A key that was sent and does not work is refused, and having
// none is not, as the tournaments' list has it.
async fn players(
    sport: WorldRankingSport,
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match counted(&mediator, &allowances, &parts, Asks::Read).await {
            Ok(counted) => counted,
            Err(refused) => return refused,
        };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let asked = asked_in(parts.uri.query());
    let query = match asked_of(sport, &asked) {
        Ok(query) => query,
        Err(refused) => return with_headers(refused, &headers),
    };
    // Asked for from the start, the sport's names are refreshed first, so that the list an app
    // reads is the rankings' as they are now. Only once the asking has been checked, so that a
    // refused request reads nothing, and not for a HEAD, which is asked only to see what the answer
    // would be. A refresh that fails is logged and the list is answered as it is kept: the app
    // asked for the players, not for the refresh.
    if !asked.contains_key("page") && parts.method == Method::GET {
        let refreshing = RefreshWorldRankingPlayerNames::new(
            requested_at.moment(),
            website_of(&parts.extensions).host(),
            sport,
        );
        if let Err(failure) = mediator.send(refreshing).await {
            tracing::error!(
                err.message = %failure,
                "The {} names could not be refreshed",
                said_of(sport)
            );
        }
    }
    let answer = match mediator.query(query).await {
        // By its mark alone, as the tournaments' list is: a date alone does not say the list is the
        // one the app has, and the mark is exact.
        Ok(page) => send_conditionally(&parts.headers, said(sport, &page), page.changed_at),
        // Written as whole numbers but out of the range there is, or too large to be one the site
        // can count.
        Err(failure) => match failure.downcast_ref::<Refused>().map(Refused::code) {
            Some(code) if answered_as(code).is_some() => refused_as(sport, code),
            _ => Failed(failure).into_response(),
        },
    };
    with_headers(answer, &headers)
}

// The query `asked` makes, or the answer that refuses it, each checked in the order the TypeScript
// site checks them, so that a request wrong in two ways is told the same of it by both.
fn asked_of(
    sport: WorldRankingSport,
    asked: &HashMap<String, String>,
) -> Result<WorldRankingPlayersForApps, Response> {
    let field = |name: &str| asked.get(name).map(String::as_str);
    let changed_since = match field("changedSince") {
        None => None,
        Some(written) => Some(moment_of(written).ok_or_else(|| {
            refusal(
                StatusCode::BAD_REQUEST,
                &format!("{}.ChangedSinceNotAMoment", code_of(sport)),
                "changedSince is a moment, written as 2026-03-01T10:00:00Z.",
                Some("changedSince"),
            )
        })?),
    };
    let page = field("page");
    if page.is_some_and(|page| !is_whole_number(page)) {
        return Err(refused_as(sport, "WorldRankingPlayersForApps.PageNotWhole"));
    }
    let page_size = field("pageSize");
    if page_size.is_some_and(|size| !is_whole_number(size)) {
        return Err(refused_as(
            sport,
            "WorldRankingPlayersForApps.PageSizeNotWhole",
        ));
    }
    Ok(WorldRankingPlayersForApps {
        sport,
        changed_since,
        page: page.map_or(1.0, number_of),
        page_size: page_size.map_or(MOST_ASKED, number_of),
    })
}

// The page as the API says it, each player with a mark of its own.
fn said(sport: WorldRankingSport, page: &WorldRankingPlayersForAppsPage) -> String {
    let players: Vec<String> = page
        .players
        .iter()
        .map(|each| {
            let mut fields = vec![
                ("id", text(&each.id)),
                ("worldRankingId", each.world_ranking_id.to_string()),
                ("name", text(&each.name)),
            ];
            // Golf croquet's players always have one. Association croquet's have one once the
            // rankings' list has been read since they were added.
            if let Some(country) = &each.country {
                fields.push(("country", text(country)));
            }
            fields.extend([
                (
                    "games",
                    text(&world_ranking_player_games_href(sport, &each.id)),
                ),
                (
                    "archivedAt",
                    or_null(each.archived_at.map(|at| text(&at.to_iso_string()))),
                ),
                ("changedAt", text(&each.changed_at.to_iso_string())),
            ]);
            marked(&fields)
        })
        .collect();
    object(&[
        ("worldRankingPlayers", format!("[{}]", players.join(","))),
        ("total", page.total.to_string()),
        ("page", page.page.to_string()),
        ("pageSize", page.page_size.to_string()),
        ("next", or_null(page.next.map(|next| next.to_string()))),
    ])
}
