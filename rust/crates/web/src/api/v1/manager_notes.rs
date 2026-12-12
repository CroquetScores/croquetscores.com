//! A tournament's manager notes, added by asking (managerNotes.feature), as `managerNotes.ts`
//! answers it for the TypeScript site: `POST /api/v1/tournaments/{id}/notes`, with the tournament
//! named by the part of its id after `tournament/`, so that the id is one segment of the address.
//! It was at `/api/site/tournaments/{id}/notes`, and is only here now. The admin lists, edits and
//! deletes notes at `/api/site` (api/site/notes.rs).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::add_manager_note::AddManagerNote;

use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{asked_to_change_up_to, made};
use crate::request_body::{NOTE_BODY_LIMIT, text_of};
use crate::requested_at::RequestedAt;

/// A note added, its title and its description as the note dialog sends them, and answered with
/// its id. Its body may be as large as a note's (`NOTE_BODY_LIMIT`), since a description may be far
/// longer than anything else the API is sent.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn add_note(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let asked =
        match asked_to_change_up_to(&mediator, &allowances, id, request, NOTE_BODY_LIMIT).await {
            Ok(asked) => asked,
            Err(answer) => return answer,
        };
    let added = mediator
        .send(AddManagerNote::new(
            asked.writer,
            asked.tournament,
            text_of(&asked.said, "title"),
            text_of(&asked.said, "description"),
            requested_at.moment(),
        ))
        .await;
    made(added.map(|id| id.value().to_owned()), &asked.headers)
}
