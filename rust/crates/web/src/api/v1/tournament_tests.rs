//! A tournament's tests, added by asking (tournamentTests.feature), as `tournamentTests.ts` answers
//! it for the TypeScript site: `POST /api/v1/tournaments/{id}/tests`, with the tournament named by
//! the part of its id after `tournament/`, so that the id is one segment of the address. It was at
//! `/api/site/tournaments/{id}/tests`, and is only here now.
//!
//! A test is a competition of its own, and is moved, archived and restored as any competition is.
//! One made Advantage where the website does not offer Advantage Golf Croquet is refused, and
//! nothing is kept (advantage.feature), as `tournamentTests.ts` refuses it, once it is known whose
//! request it is, as a competition is (`add_competition.rs`).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_test::AddTest;

use crate::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::api::v1::add_competition::not_offered;
use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::with_headers;
use crate::api::v1::writer::{asked_to_change, made};
use crate::errors::Failed;
use crate::request_body::test_from;
use crate::requested_at::RequestedAt;

/// A test added, as whoever the request is for adds one, and answered with its id, which is a
/// competition's.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_test(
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
    let added = mediator
        .send(AddTest::new(
            asked.writer,
            asked.tournament,
            test_from(&asked.said),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}
