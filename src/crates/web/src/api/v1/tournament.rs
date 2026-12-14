//! `GET /api/v1/tournaments/{id}`: a tournament, its competitions, its players and its teams, for
//! apps (tournament.feature), as `tournament.ts` answers it for the TypeScript site. It follows the
//! list's conventions (tournaments.rs): the tournament is named by the part of its id after
//! `tournament/`, and the answer says whether it has changed, by its mark or by its date.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::tournament_contents::TournamentForAppsRead;
use croquetscores_application::operations::tournaments::tournament_for_apps::TournamentForApps;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally_by_date, text};
use crate::api::v1::hrefs::{competition_href, tournament_href, uri_of};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::{admitted, refusal, with_headers};
use crate::errors::Failed;
use crate::site::website_of;

/// The tournament named by the part of its id after `tournament/`. A key that was sent and does
/// not work is refused, and having none is not, as the list's is. A key made for one tournament
/// reads that one and no other, as it writes to no other (permissions.feature).
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn tournament(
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
    let id = match id {
        Ok(Path(id)) => format!("tournament/{id}"),
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    if caller
        .key
        .as_ref()
        .and_then(|key| key.tournament.as_deref())
        .is_some_and(|limited_to| limited_to != id)
    {
        return with_headers(
            refusal(
                StatusCode::FORBIDDEN,
                "ApiKey.LimitedToAnotherTournament",
                "The API key was made for another tournament.",
                None,
            ),
            &headers,
        );
    }
    let read = mediator
        .query(TournamentForApps {
            website: website_of(&parts.extensions).host().to_owned(),
            tournament: id,
        })
        .await;
    let answer = match read {
        Ok(read) => send_conditionally_by_date(&parts.headers, said(&read), read.changed_at),
        Err(failure)
            if failure.downcast_ref::<Refused>().map(Refused::code)
                == Some("TournamentForApps.NoSuchTournament") =>
        {
            refusal(
                StatusCode::NOT_FOUND,
                "Tournament.NotFound",
                "There is no such tournament.",
                None,
            )
        }
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, &headers)
}

// The tournament as the API says it, its fields in the TypeScript site's order, so that its mark is
// the one that site gives.
fn said(read: &TournamentForAppsRead) -> String {
    let competitions: Vec<String> = read
        .competitions
        .iter()
        .map(|each| {
            marked(&[
                ("id", text(&each.id)),
                ("name", text(&each.name)),
                ("kind", text(&each.kind)),
                ("uri", text(&uri_of(&each.address))),
                ("href", text(&competition_href(&read.id, &each.id))),
                ("changedAt", text(&each.changed_at.to_iso_string())),
            ])
        })
        .collect();
    let players: Vec<String> = read
        .players
        .iter()
        .map(|each| {
            marked(&[
                ("id", text(&each.id)),
                ("name", text(&each.name)),
                ("worldRankingName", text(&each.world_ranking_name)),
                ("handicap", or_null(each.handicap.as_deref().map(number_of))),
                (
                    "representing",
                    or_null(each.representing.as_deref().map(text)),
                ),
            ])
        })
        .collect();
    let teams: Vec<String> = read
        .teams
        .iter()
        .map(|each| {
            let players: Vec<String> = each
                .players
                .iter()
                .map(|player| {
                    object(&[
                        ("id", text(&player.id)),
                        ("name", text(&player.name)),
                        ("worldRankingName", text(&player.world_ranking_name)),
                    ])
                })
                .collect();
            marked(&[
                ("id", text(&each.id)),
                ("name", text(&each.name)),
                ("shortName", text(&each.short_name)),
                ("players", format!("[{}]", players.join(","))),
            ])
        })
        .collect();
    object(&[
        ("id", text(&read.id)),
        ("name", text(&read.name)),
        ("starts", text(&read.starts)),
        ("finishes", text(&read.finishes)),
        ("country", text(&read.country)),
        ("region", or_null(read.region.as_deref().map(text))),
        ("sport", text(&read.sport)),
        ("uri", text(&uri_of(&read.address))),
        ("href", text(&tournament_href(&read.id))),
        ("national", read.national.to_string()),
        ("international", read.international.to_string()),
        ("changedAt", text(&read.changed_at.to_iso_string())),
        ("competitions", format!("[{}]", competitions.join(","))),
        ("players", format!("[{}]", players.join(","))),
        ("teams", format!("[{}]", teams.join(","))),
    ])
}

/// A handicap, which the read model keeps as text, said as a number, as JavaScript's `Number`
/// reads it and `JSON.stringify` writes it: "4.0" and "+4" are 4, and what is no number is `null`.
#[must_use]
pub fn number_of(written: &str) -> String {
    let trimmed = written.trim();
    let read: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse().unwrap_or(f64::NAN)
    };
    if !read.is_finite() {
        return "null".to_owned();
    }
    // JavaScript writes no sign on nought and no fraction on a whole number.
    if read == 0.0 {
        return "0".to_owned();
    }
    let written = serde_json::Value::from(read).to_string();
    written
        .strip_suffix(".0")
        .map_or_else(|| written.clone(), str::to_owned)
}
