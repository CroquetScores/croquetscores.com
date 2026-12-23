//! `PATCH /api/v1/tournaments/{id}`: what a tournament is, changed (`tournament_details.feature`),
//! with the tournament named by the part of its id after `tournament/`. It takes the fields
//! creating a tournament takes, and only those that are to change.
//!
//! The website's Edit page sends its form here too, everything the tournament is said again, since
//! the form began as the tournament was; the website's own interface does not change a tournament,
//! so the two are held to the same rules by being one. An app reads less of a tournament than that
//! form shows (tournament.rs leaves out its format and its subtitle, among others), so a change that
//! had to say everything would have an app send what it never read, and blank whatever it did not
//! know of. What is left out is filled in here from the tournament as it is now.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::itself::tournament_to_change::{
    ChangingTournament, TournamentToChangeById,
};
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_domain::refused::Refused;
use serde_json::Value;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::with_headers;
use crate::api::v1::writer::asked_to_change;
use crate::requests::body::tournament_from;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;

/// The tournament changed as the body says, as whoever the request is for changes it, and answered
/// with its id and where the site shows it now.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn change_tournament(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let asked_now = || TournamentToChangeById {
        account: asked.writer.clone(),
        tournament: asked.tournament.clone(),
    };
    let changed = async {
        // Asked first, so whoever may not change it, and a tournament there is not, are refused
        // with the codes the change itself would give, before what the body says is looked at.
        let before = mediator.query(asked_now()).await?;
        let details = filled_in(&asked.said, &before).ok_or_else(|| -> Failure {
            Box::new(Refused::new(
                "UpdateTournament.NothingSent",
                "Nothing a tournament has was sent to be changed.",
            ))
        })?;
        mediator
            .send(UpdateTournament::new(
                asked.writer.clone(),
                asked.tournament.clone(),
                details,
                requested_at.moment(),
            ))
            .await?;
        mediator.query(asked_now()).await
    }
    .await;
    answered(changed, &asked.headers)
}

// What the tournament is to be: each field the body sends, and the rest as the tournament is now;
// nothing where the body sends none of the fields a tournament has. The body is read as creating a
// tournament reads it, so that a field means the same in both, and a field sent with nothing in it,
// as `"region": null` is, is a change to nothing.
fn filled_in(body: &Value, now: &ChangingTournament) -> Option<TournamentRequest> {
    // The moments as they are kept, and not the days the form shows, which would move a
    // tournament that starts at any time but midnight to the midnight of its day.
    let mut whole = serde_json::json!({
        "name": now.name,
        "starts": now.starts_at,
        "finishes": now.finishes_at,
        "format": now.format,
        "sport": now.sport,
        "country": now.country,
        "region": now.region,
        "subtitle": now.subtitle,
        "levelTestsDrawn": now.level_tests_drawn,
        "national": now.national,
        "international": now.international,
    });
    let (whole_fields, sent) = (whole.as_object_mut()?, body.as_object()?);
    // A region is one of its country's, so a new country sent alone is in none of its regions
    // rather than refused for keeping one of the old country's.
    if sent.contains_key("country") && !sent.contains_key("region") {
        whole_fields.insert("region".to_owned(), Value::Null);
    }
    let mut named = false;
    for (field, value) in sent {
        if let Some(kept) = whole_fields.get_mut(field) {
            value.clone_into(kept);
            named = true;
        }
    }
    named.then(|| tournament_from(&whole))
}

// The tournament's id and where it is found now, or what refused the change as the API answers any
// refusal; kept by nobody either way.
fn answered(changed: Result<ChangingTournament, Failure>, headers: &HeaderMap) -> Response {
    let answer = match changed {
        Ok(after) => (
            StatusCode::OK,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            serde_json::json!({ "id": after.id, "address": after.address }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, headers)
}
