//! `GET /api/v1/tournaments/{id}`: a tournament, its competitions, its players and its teams, for
//! apps (tournament.feature). It follows the list's conventions (`tournaments/in_year.rs`): the
//! tournament is named by the part of its id after `tournament/`, and the answer says whether it
//! has changed, by its mark or by its date.
//!
//! `GET /api/v1/tournaments/at/{year}/{sport}/{slug}` answers the same of the tournament whose page
//! is at that address, since an app is often given a page rather than an id (#1642), and would
//! otherwise page through the year's list to find it, each page counted.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::for_apps::tournament_for_apps::TournamentForApps;
use croquetscores_application::operations::tournaments::itself::tournament_contents::TournamentForAppsRead;
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddresses;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::sport::Sport;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally_by_date, text};
use crate::api::v1::hrefs::{competition_href, tournament_href, uri_of};
use crate::api::v1::rate_limit::{Allowances, Asks, Caller, Counted};
use crate::api::v1::{admitted, refusal, with_headers};
use crate::serving::errors::Failed;
use crate::serving::site::website_of;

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
    with_headers(answered(&mediator, &parts, &caller, id).await, &headers)
}

/// The tournament whose page is at `{year}/{sport}/{slug}` now, answered as it is by its id. An
/// address it has moved on from, as when it is moved to another sport, finds nothing: the app would
/// otherwise be given a tournament whose `uri` is not the one it asked for, and could not tell
/// whether that was the one it meant. A key that does not work is refused before the address is
/// looked for, as it is before the tournament is read by its id, and a key made for one tournament
/// is refused at any address but that tournament's, as it is any id but its own.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn tournament_at(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    address: Result<Path<(String, String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match admitted(&mediator, &allowances, &mut parts, Asks::Read).await {
            Ok(admitted) => admitted,
            Err(refused) => return refused,
        };
    let address = match address {
        Ok(Path((year, sport, slug))) => format!("{year}/{sport}/{slug}"),
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let found = mediator
        .query(TournamentsAtAddresses {
            website: website_of(&parts.extensions).host().to_owned(),
            addresses: vec![address],
        })
        .await;
    let answer = match found {
        Ok(found) => match found.into_iter().next() {
            Some(tournament) => answered(&mediator, &parts, &caller, tournament.id).await,
            // A key made for one tournament is refused anything else, as it is by id, whether a
            // tournament is at the address or not.
            None if limited_to(&caller).is_some() => limited_elsewhere(),
            None => not_found(),
        },
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, &headers)
}

// The tournament `id` as the caller is answered with it, whichever way it was asked for: a key made
// for one tournament reads that one and no other, as it writes to no other (permissions.feature).
async fn answered(mediator: &Mediator, parts: &Parts, caller: &Caller, id: String) -> Response {
    if limited_to(caller).is_some_and(|limited_to| limited_to != id) {
        return limited_elsewhere();
    }
    let read = mediator
        .query(TournamentForApps {
            website: website_of(&parts.extensions).host().to_owned(),
            tournament: id,
        })
        .await;
    match read {
        Ok(read) => sent(&parts.headers, &read),
        Err(failure)
            if failure.downcast_ref::<Refused>().map(Refused::code)
                == Some("TournamentForApps.NoSuchTournament") =>
        {
            not_found()
        }
        Err(failure) => Failed(failure).into_response(),
    }
}

// The tournament the caller's key was made for, where it was made for one.
fn limited_to(caller: &Caller) -> Option<&str> {
    caller
        .key
        .as_ref()
        .and_then(|key| key.tournament.as_deref())
}

fn limited_elsewhere() -> Response {
    refusal(
        StatusCode::FORBIDDEN,
        "ApiKey.LimitedToAnotherTournament",
        "The API key was made for another tournament.",
        None,
    )
}

fn sent(asked: &HeaderMap, read: &TournamentForAppsRead) -> Response {
    send_conditionally_by_date(asked, said(read), read.changed_at)
}

fn not_found() -> Response {
    refusal(
        StatusCode::NOT_FOUND,
        "Tournament.NotFound",
        "There is no such tournament.",
        None,
    )
}

// The tournament as the API says it, its fields in a fixed order, so that its mark is the one apps
// have been given.
fn said(read: &TournamentForAppsRead) -> String {
    // Both are the sport's, so they are worked out from it rather than kept. A sport the site no
    // longer knows says neither, rather than one it has no grounds for.
    let sport: Option<Sport> = read.sport.parse().ok();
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
                ("position", each.position.to_string()),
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
        (
            "usualMaximumHoops",
            sport.map_or_else(
                || "null".to_owned(),
                |sport| sport.usual_maximum_hoops().to_string(),
            ),
        ),
        (
            "countsTowardsWorldRankings",
            sport.map_or_else(
                || "null".to_owned(),
                |sport| sport.counts_towards_world_rankings().to_string(),
            ),
        ),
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
