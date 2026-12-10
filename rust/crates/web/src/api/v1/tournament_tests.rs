//! A tournament's tests, added by asking (tournamentTests.feature), as `tournamentTests.ts` answers
//! it for the TypeScript site: `POST /api/v1/tournaments/{id}/tests`, with the tournament named by
//! the part of its id after `tournament/`, so that the id is one segment of the address. It was at
//! `/api/site/tournaments/{id}/tests`, and is only here now.
//!
//! A test is a competition of its own, and is moved, archived and restored as any competition is.
//! Refusing one made Advantage where the website does not offer Advantage Golf Croquet, as
//! `tournamentTests.ts` refuses it, is advantage.feature's, which asks it here, and comes with the
//! rest of that refusal (advantage_golf_croquet.rs).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_test::AddTest;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change, made};
use crate::request_body::test_from;
use crate::requested_at::RequestedAt;

/// A test added, as whoever the request is for adds one, and answered with its id, which is a
/// competition's.
pub async fn add_test(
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
