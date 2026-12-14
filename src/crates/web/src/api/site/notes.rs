//! A tournament's notes, as its manager lists them, opens one to edit it, edits it and deletes it
//! (managerNotes.feature). Ported from the routes of `src/web/api/site/index.ts` beneath
//! `/tournaments/:id/notes`.
//!
//! A note is named in the address by the part of its id after `manager-note/`. Only the
//! tournament's managers may do any of it, which is the tournament's to decide, as on the
//! TypeScript site: its scorers are refused as anybody else is.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::delete_manager_note::DeleteManagerNote;
use croquetscores_application::operations::tournaments::edit_manager_note::EditManagerNote;
use croquetscores_application::operations::tournaments::manager_note_to_edit::ManagerNoteToEdit;
use croquetscores_application::operations::tournaments::manager_notes_of_tournament::ManagerNotesOfTournament;

use super::{done, listed_as, said_by, signed_in_or_refused};
use crate::api::v1::conditional::{object, text};
use crate::errors::{Failed, not_there};
use crate::request_body::{NOTE_BODY_LIMIT, said_in_up_to, text_of};
use crate::requested_at::RequestedAt;

/// The router given, with the routes of a tournament's notes on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_notes(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router
        .route(
            "/api/site/tournaments/{id}/notes",
            get(notes).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/notes/{note}",
            get(note_to_edit)
                .put(edit_note)
                .delete(delete_note)
                .fallback(|| async { not_there() }),
        )
}

// A tournament's notes, as its manager lists them, the newest first, each without what it says,
// which a list has no use for.
async fn notes(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let headings = mediator
        .query(ManagerNotesOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = headings
        .iter()
        .map(|heading| {
            object(&[
                ("id", text(&heading.id)),
                ("title", text(&heading.title)),
                ("slug", text(&heading.slug)),
                ("writtenAt", text(&heading.written_at.to_iso_string())),
                ("changedAt", text(&heading.changed_at.to_iso_string())),
            ])
        })
        .collect();
    Ok(listed_as(&object(&[(
        "notes",
        format!("[{}]", listed.join(",")),
    )])))
}

// One of a tournament's notes, as its manager edits it: asked for by itself once it is chosen,
// since the list it is chosen from holds no description. A note that says nothing is answered
// with no description, as JSON leaves out what is undefined.
async fn note_to_edit(
    State(mediator): State<Arc<Mediator>>,
    Path((id, note)): Path<(String, String)>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let note = mediator
        .query(ManagerNoteToEdit {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
            note: format!("manager-note/{note}"),
        })
        .await?;
    let mut fields = vec![("title", text(&note.title))];
    if let Some(description) = &note.description {
        fields.push(("description", text(description)));
    }
    Ok(listed_as(&object(&fields)))
}

// A note edited, as the note dialog sends it: its title and what it says, a description left empty
// being none. Its body may be as large as a note's (`NOTE_BODY_LIMIT`), and is read before the
// reader is asked, as Fastify reads it before any handler.
async fn edit_note(
    State(mediator): State<Arc<Mediator>>,
    Path((id, note)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in_up_to(&parts.headers, body, NOTE_BODY_LIMIT).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(EditManagerNote::new(
            reader.value(),
            format!("tournament/{id}"),
            format!("manager-note/{note}"),
            text_of(&said, "title"),
            text_of(&said, "description"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A note deleted, for good. A body sent with it is read before the reader is asked, as Fastify
// reads one sent with a deletion, though nothing in it is used.
async fn delete_note(
    State(mediator): State<Arc<Mediator>>,
    Path((id, note)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match said_by(request).await? {
        Ok((_, reader)) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(DeleteManagerNote::new(
            reader,
            format!("tournament/{id}"),
            format!("manager-note/{note}"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}
