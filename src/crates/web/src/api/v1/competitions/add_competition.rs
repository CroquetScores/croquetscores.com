//! `POST /api/v1/tournaments/{id}/competitions`: a competition added to a tournament
//! (`add_competition.feature`), as the competition dialog sends it: its kind, its name, and the
//! shape its kind has. Answered with its id. It was at `/api/site/tournaments/{id}/competitions`,
//! and is only here now.
//!
//! One made Advantage where the website does not offer Advantage Golf Croquet is refused, and
//! nothing is kept (advantage.feature), once it is known whose request it is, as a test is
//! (`tournament_tests.rs`). A losers knockout is not asked, since it takes its rules from the
//! knockout whose losers it takes.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_competitions::add_block::{
    AddBlock, BlockRequest,
};
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::{
    AddKnockout, KnockoutRequest, LosersKnockoutRequest,
};
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::AddLosersKnockout;
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::{
    AddSwiss, SwissRequest,
};
use serde_json::Value;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::api::v1::{refusal, with_headers};
use crate::requests::body::{number_of, numbers_of, optional_text_of, rules_of, text_of};
use crate::requests::requested_at::RequestedAt;
use crate::serving::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::serving::errors::Failed;

/// A competition added, of the kind the body names, a block where it names none of the others, as
/// whoever the request is for adds one, and answered with its id.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_competition(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(advantage): Extension<AdvantageOffered>,
    requested_at: RequestedAt,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let offered = advantage.to(request.extensions());
    let asked = match asked_to_change(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let kind = text_of(&asked.said, "kind");
    if kind != "losers-knockout" {
        match makes_advantage_not_offered(
            &mediator,
            offered,
            &asked.said,
            &asked.writer,
            &asked.tournament,
            None,
        )
        .await
        {
            Ok(false) => {}
            Ok(true) => return with_headers(not_offered(), &asked.headers),
            Err(failure) => return with_headers(Failed(failure).into_response(), &asked.headers),
        }
    }
    let (writer, tournament, at, body) = (
        asked.writer,
        asked.tournament,
        requested_at.moment(),
        &asked.said,
    );
    let name = text_of(body, "name");
    let added = match kind.as_str() {
        // The knockout whose losers it takes is named by its bare id, as the competitions of a
        // tournament are everywhere in this API.
        "losers-knockout" => {
            mediator
                .send(AddLosersKnockout::new(
                    writer,
                    tournament,
                    name,
                    format!("competition/{}", text_of(body, "from")),
                    number_of(body, "round"),
                    at,
                ))
                .await
        }
        "knockout" => {
            let knockout = KnockoutRequest {
                name,
                places: number_of(body, "places"),
                rounds: numbers_of(body, "rounds"),
                rules: rules_of(body),
                losers: losers_of(body),
            };
            mediator
                .send(AddKnockout::new(writer, tournament, knockout, at))
                .await
        }
        "swiss" => {
            let swiss = SwissRequest {
                name,
                best_of: number_of(body, "bestOf"),
                rules: rules_of(body),
            };
            mediator
                .send(AddSwiss::new(writer, tournament, swiss, at))
                .await
        }
        _ => {
            let block = BlockRequest {
                name,
                best_of: number_of(body, "bestOf"),
                rounds: number_of(body, "rounds"),
                rules: rules_of(body),
                tie_break: optional_text_of(body, "tieBreak"),
            };
            mediator
                .send(AddBlock::new(writer, tournament, block, at))
                .await
        }
    };
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}

// The losers knockouts a knockout is added with, each its name and the round it takes losers from,
// as `losersOf` reads them: none where no list was sent.
fn losers_of(body: &Value) -> Vec<LosersKnockoutRequest> {
    body.get("losers")
        .and_then(Value::as_array)
        .map_or_default(|each| {
            each.iter()
                .map(|losers| LosersKnockoutRequest {
                    name: text_of(losers, "name"),
                    round: number_of(losers, "round"),
                })
                .collect()
        })
}

/// The refusal of a request that would make a competition Advantage where the website does not
/// offer Advantage Golf Croquet, in the API's one shape, as a test is refused (`tournament_tests.rs`).
#[must_use]
pub fn not_offered() -> Response {
    refusal(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Advantage.NotOffered",
        "The website does not offer Advantage Golf Croquet.",
        Some("advantage"),
    )
}
