//! `GET /api/v1/tournaments/changed-year`: the tournaments that have come into another year than
//! the one they were in, for apps (changedYear.feature), as `changedYear.ts` answers it for the
//! TypeScript site. It follows the list's
//! conventions (tournaments.rs): what is asked for in the address, how a page says where the next
//! is, and how an answer says whether it has changed.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::tournaments_changed_year::{
    TournamentYearChanged, TournamentsChangedYear,
};
use croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsPage;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::tournaments::{MOST_ASKED, asked_in, is_whole_number, moment_of, number_of};
use crate::api::v1::{refusal, with_headers};
use crate::errors::Failed;
use crate::site::website_of;

// What the application refuses of what was asked, by its code, said as the list of a year's says
// the same: the code the API answers, the field it is about, and a sentence.
fn answered_as(refused: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match refused {
        "TournamentsChangedYear.PageNotWhole" => (
            "Tournaments.PageNotWhole",
            "page",
            "The page is a whole number, from 1.",
        ),
        "TournamentsChangedYear.PageOutOfRange" => (
            "Tournaments.PageOutOfRange",
            "page",
            "The first page is page 1.",
        ),
        "TournamentsChangedYear.PageSizeNotWhole" => (
            "Tournaments.PageSizeNotWhole",
            "pageSize",
            "The page size is a whole number, up to 100.",
        ),
        "TournamentsChangedYear.PageSizeOutOfRange" => (
            "Tournaments.PageSizeOutOfRange",
            "pageSize",
            "A page holds at least one tournament.",
        ),
        _ => return None,
    })
}

fn refused_as(refused: &str) -> Response {
    let (code, field, message) =
        answered_as(refused).expect("Only a refusal in the table is answered by it.");
    refusal(StatusCode::BAD_REQUEST, code, message, Some(field))
}

/// The tournaments that changed year, a page at a time. A key that was sent and does not work is refused,
/// and having none is not, as the list's is.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says. Otherwise never in practice: only a refusal the API's table of
/// them names is answered by it.
pub async fn changed_year(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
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
    let website = website_of(&parts.extensions).host().to_owned();
    let answer = match asked_of(&asked, website) {
        Err(refused) => refused,
        Ok(query) => match mediator.query(query).await {
            // By its mark alone, as the list of a year's is: a list that has lost a tournament has
            // no newer date to say so by.
            Ok(page) => send_conditionally(&parts.headers, said(&page), page.changed_at),
            Err(failure) => match failure.downcast_ref::<Refused>().map(Refused::code) {
                Some(code) if answered_as(code).is_some() => refused_as(code),
                _ => Failed(failure).into_response(),
            },
        },
    };
    with_headers(answer, &headers)
}

// The query `asked` makes of `website`, or the answer that refuses it, each checked in the order
// the TypeScript site checks them.
fn asked_of(
    asked: &HashMap<String, String>,
    website: String,
) -> Result<TournamentsChangedYear, Response> {
    let field = |name: &str| asked.get(name).map(String::as_str);
    let changed_since = match field("changedSince") {
        None => None,
        Some(written) => Some(moment_of(written).ok_or_else(|| {
            refusal(
                StatusCode::BAD_REQUEST,
                "Tournaments.ChangedSinceNotAMoment",
                "changedSince is a moment, written as 2026-03-01T10:00:00Z.",
                Some("changedSince"),
            )
        })?),
    };
    let page = field("page");
    if page.is_some_and(|page| !is_whole_number(page)) {
        return Err(refused_as("TournamentsChangedYear.PageNotWhole"));
    }
    let page_size = field("pageSize");
    if page_size.is_some_and(|size| !is_whole_number(size)) {
        return Err(refused_as("TournamentsChangedYear.PageSizeNotWhole"));
    }
    Ok(TournamentsChangedYear {
        website,
        changed_since,
        page: page.map_or(1.0, number_of),
        page_size: page_size.map_or(MOST_ASKED, number_of),
    })
}

// The page as the API says it, each tournament's fields in the TypeScript site's order, so that its
// mark is the one that site gives.
fn said(page: &TournamentsForAppsPage<TournamentYearChanged>) -> String {
    let tournaments: Vec<String> = page
        .tournaments
        .iter()
        .map(|each| {
            marked(&[
                ("tournamentId", text(&each.tournament_id)),
                ("previousYear", each.previous_year.to_string()),
                ("newYear", each.new_year.to_string()),
            ])
        })
        .collect();
    object(&[
        ("tournaments", format!("[{}]", tournaments.join(","))),
        ("total", page.total.to_string()),
        ("page", page.page.to_string()),
        ("pageSize", page.page_size.to_string()),
        ("next", or_null(page.next.map(|next| next.to_string()))),
    ])
}
