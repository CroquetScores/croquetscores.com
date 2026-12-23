//! A tournament's manager notes (`manager_notes.feature`): added with `POST
//! /api/v1/tournaments/{id}/notes`, listed with `GET` there, one opened with `GET
//! .../notes/{note}`, edited with `POST .../notes/{note}/edit` and deleted with `POST
//! .../notes/{note}/delete`. The tournament is named by the part of its id after `tournament/` and
//! a note by the part of its id after `manager-note/`, so that each id is one segment of the
//! address.
//!
//! Each was at `/api/site/tournaments/{id}/notes`, where the admin asked it, and is only here now,
//! so that the website and apps keep notes in the same way. Only the tournament's managers may do
//! any of it, which is the tournament's to decide: its scorers are refused as anybody else is.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNote;
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNote;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::EditManagerNote;
use croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteToEdit;
use croquetscores_application::operations::tournaments::its_notes::manager_notes_of_tournament::ManagerNotesOfTournament;

use crate::api::v1::conditional::{object, text};
use crate::api::v1::rate_limit::Allowances;
use crate::api::v1::writer::{
    asked_to_change, asked_to_change_up_to, asked_to_read, changed, made, read_for,
};
use crate::requests::body::{NOTE_BODY_LIMIT, text_of};
use crate::requests::requested_at::RequestedAt;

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

/// The tournament's notes, the most recently written first, each without what it says, which a
/// list has no use for.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn notes(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_read(&mediator, &allowances, id, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let listed = mediator
        .query(ManagerNotesOfTournament {
            account: asked.reader,
            tournament: asked.tournament,
        })
        .await
        .map(|headings| {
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
            object(&[("notes", format!("[{}]", listed.join(",")))])
        });
    read_for(listed, &asked.headers)
}

/// One of the tournament's notes, as its manager edits it: asked for by itself once it is chosen,
/// since the list it is chosen from holds no description. A note that says nothing is answered
/// with no description, as JSON leaves out what is undefined.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn note(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_read(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let opened = mediator
        .query(ManagerNoteToEdit {
            account: asked.reader,
            tournament: asked.tournament,
            note: format!("manager-note/{}", asked.segments.1),
        })
        .await
        .map(|note| {
            let mut fields = vec![("title", text(&note.title))];
            if let Some(description) = &note.description {
                fields.push(("description", text(description)));
            }
            object(&fields)
        });
    read_for(opened, &asked.headers)
}

/// A note edited, as the note dialog sends it: its title and what it says, a description left
/// empty being none. Its body may be as large as a note's (`NOTE_BODY_LIMIT`).
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn edit_note(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked =
        match asked_to_change_up_to(&mediator, &allowances, ids, request, NOTE_BODY_LIMIT).await {
            Ok(asked) => asked,
            Err(answer) => return answer,
        };
    let edited = mediator
        .send(EditManagerNote::new(
            asked.writer,
            asked.tournament,
            format!("manager-note/{}", asked.segments.1),
            text_of(&asked.said, "title"),
            text_of(&asked.said, "description"),
            requested_at.moment(),
        ))
        .await;
    changed(edited, &asked.headers)
}

/// A note deleted, for good. A body sent with it is read, though nothing in it is used.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn delete_note(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let deleted = mediator
        .send(DeleteManagerNote::new(
            asked.writer,
            asked.tournament,
            format!("manager-note/{}", asked.segments.1),
            requested_at.moment(),
        ))
        .await;
    changed(deleted, &asked.headers)
}
