//! `GET /api/v1/tournaments/{tournament}/competitions/{competition}`: a competition of a tournament,
//! for apps (competition.feature), as `competition.ts` answers it for the TypeScript site. It
//! follows the conventions of the others (tournaments.rs): the tournament and the competition are
//! named by the part of their ids after their kind, and an answer says whether it has changed, by
//! its mark or by its date.
//!
//! `competition.ts` answers a competition's games and its standings by the same steps
//! ([`answering`]), and they come here as games.feature and standings.feature are converted.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::competition_of_tournament_for_apps::{
    CompetitionOfTournamentForApps, CompetitionToTell,
};
use croquetscores_application::operations::tournaments::tournament_contents::CompetitionHead;
use croquetscores_application::query::Query;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{object, send_conditionally_by_date, text};
use crate::api::v1::hrefs::{competition_href, games_href, standings_href, uri_of};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::{admitted, refusal, with_headers};
use crate::errors::Failed;
use crate::site::website_of;

/// The tournament and the competition an address names, each by the part of its id after its kind.
pub struct Named {
    /// The part of the tournament's id after `tournament/`.
    pub tournament: String,
    /// The part of the competition's id after `competition/`.
    pub competition: String,
}

/// What is asked of the application for a read of a competition: the website, by its host, the
/// tournament and the competition, each as its id is written.
pub struct Asking {
    /// The website being read, by its host.
    pub website: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

// What the application's refusal of a read of a competition is, said as the API says it, by what
// follows the operation's name in its code.
fn refused_as(refused: &str) -> Option<Response> {
    let (status, code, message) = match refused {
        "NoSuchTournament" => (
            StatusCode::NOT_FOUND,
            "Tournament.NotFound",
            "There is no such tournament.",
        ),
        "NoSuchCompetition" => (
            StatusCode::NOT_FOUND,
            "Competition.NotFound",
            "There is no such competition.",
        ),
        "NoStandings" => (
            StatusCode::NOT_FOUND,
            "Competition.HasNoStandings",
            "A knockout and a test have no standings.",
        ),
        _ => return None,
    };
    Some(refusal(status, code, message, None))
}

/// The fields every read of a competition begins with, in the TypeScript site's order, so that a
/// mark made of them is the one that site gives.
#[must_use]
pub fn head_of(head: &CompetitionHead, named: &Named) -> Vec<(&'static str, String)> {
    vec![
        ("id", text(&head.id)),
        ("name", text(&head.name)),
        ("kind", text(&head.kind)),
        (
            "href",
            text(&competition_href(&named.tournament, &named.competition)),
        ),
        ("changedAt", text(&head.changed_at.to_iso_string())),
    ]
}

/// A read of a competition, by the same steps for each, as `competition.ts` has one for the three:
/// the request counted and its ids found one segment each, a key that was sent and does not work
/// refused and having none not, a key made for another tournament refused, then the query `asked`
/// makes sent and what it read said by `said`, answered not modified by its mark or by the date the
/// competition last changed. `operation` is the name the application's refusals of it begin with.
pub async fn answering<Q: Query>(
    mediator: &Mediator,
    allowances: &Allowances,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
    operation: &str,
    asked: impl FnOnce(Asking) -> Q,
    said: impl FnOnce(&Q::Answer, &Named) -> (String, ReadOnlyDate),
) -> Response {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match admitted(mediator, allowances, &mut parts, Asks::Read).await {
            Ok(admitted) => admitted,
            Err(refused) => return refused,
        };
    // An address whose ids could not be read is answered as axum answers one, once it is counted.
    let (tournament, competition) = match ids {
        Ok(Path(ids)) => ids,
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let named = Named {
        tournament,
        competition,
    };
    let tournament = format!("tournament/{}", named.tournament);
    // A key made for one tournament reads that one and no other.
    if caller
        .key
        .as_ref()
        .and_then(|key| key.tournament.as_deref())
        .is_some_and(|limited_to| limited_to != tournament)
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
        .query(asked(Asking {
            website: website_of(&parts.extensions).host().to_owned(),
            tournament,
            competition: format!("competition/{}", named.competition),
        }))
        .await;
    let answer = match read {
        Ok(read) => {
            let (written, changed_at) = said(&read, &named);
            send_conditionally_by_date(&parts.headers, written, changed_at)
        }
        Err(failure) => {
            let refused = failure
                .downcast_ref::<Refused>()
                .map(Refused::code)
                .and_then(|code| code.strip_prefix(operation)?.strip_prefix('.'))
                .and_then(refused_as);
            refused.unwrap_or_else(|| Failed(failure).into_response())
        }
    };
    with_headers(answer, &headers)
}

/// The competition the address names.
pub async fn competition(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    answering(
        &mediator,
        &allowances,
        ids,
        request,
        "CompetitionOfTournamentForApps",
        |asking| CompetitionOfTournamentForApps {
            website: asking.website,
            tournament: asking.tournament,
            competition: asking.competition,
        },
        competition_said,
    )
    .await
}

// The competition as the API says it: where the site shows it, and where the API tells of its
// games, which every competition has, and of its standings, which only a block and a Swiss have,
// so that a competition that has none says none.
fn competition_said(read: &CompetitionToTell, named: &Named) -> (String, ReadOnlyDate) {
    let mut fields = head_of(&read.competition, named);
    fields.push(("uri", text(&uri_of(&read.address))));
    fields.push((
        "games",
        text(&games_href(&named.tournament, &named.competition)),
    ));
    if matches!(read.competition.kind.as_str(), "block" | "swiss") {
        fields.push((
            "standings",
            text(&standings_href(&named.tournament, &named.competition)),
        ));
    }
    (object(&fields), read.competition.changed_at)
}
