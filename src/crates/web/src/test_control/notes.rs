//! A tournament's notes and commentaries, as the test control makes and changes them, by the
//! commands its public pages send, and the notes and tests it holds.

use axum::response::IntoResponse;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use axum::routing::post;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::commentaries::add_comment::AddComment;
use croquetscores_application::operations::commentaries::delete_comment::DeleteComment;
use croquetscores_application::operations::commentaries::edit_comment::EditComment;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentary;
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNote;
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNote;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::EditManagerNote;
use serde_json::Value;

use super::PREFIX;
use super::accounts::AccountsToControl;
use super::answering::{
    asked_in, body_of, made_as, manager_named, needed, not_carried_out, stamped,
};
use super::clock::SettableClock;
use super::competitions::{add_a_test, archive_a_competition, change_a_test, competition_contents};
use super::tournaments::{TournamentsToControl, archive_a_player};
use crate::requests::requested_at::Clock;
use crate::serving::errors::Failed;

// A commentary, started as the site's own dialog starts one, on the tournament `{"tournament":
// "…"}` names by its id, called what `"title"` says, by the account `"manager"` names. Answered
// with its id, as `{"id": "…"}`, and stamped at the moment `"at"` names, as a tournament is made.
pub(super) async fn start_a_commentary(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let started = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, title) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "title", "A title")?,
        );
        mediator
            .send(StartCommentary::new(
                manager,
                tournament,
                title,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match started.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, added as the site's own commentary page adds one, to the commentary `{"commentary":
// "…"}` names on the tournament `"tournament"` names, both by their ids, saying what `"text"`
// says, by the account `"manager"` names, which has to be the commentary's writer. Answered with
// its id, as `{"id": "…"}`, and stamped at the moment `"at"` names, as a tournament is made.
pub(super) async fn add_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, text) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "text", "A text")?,
        );
        mediator
            .send(AddComment::new(
                manager,
                tournament,
                commentary,
                text,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, edited as the site's own commentary page edits one, to say what `"text"` says: the
// comment `{"comment": "…"}` names in the commentary and on the tournament the body names, as
// adding one names them, by the account `"manager"` names. Answered with nothing, and stamped at
// the moment `"at"` names, as a tournament is made.
pub(super) async fn edit_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let edited = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, comment, text) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "comment", "A comment")?,
            needed(&said, "text", "A text")?,
        );
        mediator
            .send(EditComment::new(
                manager,
                tournament,
                commentary,
                comment,
                text,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match edited.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, deleted as the site's own commentary page deletes one: the comment the body names, as
// editing one names it, by the account `"manager"` names. Answered with nothing, and stamped at
// the moment `"at"` names, as a tournament is made.
pub(super) async fn delete_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let deleted = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, comment) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "comment", "A comment")?,
        );
        mediator
            .send(DeleteComment::new(
                manager,
                tournament,
                commentary,
                comment,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match deleted.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament's tests and its managers' notes, and archiving its players and competitions, as
// `tournament_contents` says.
pub(super) fn tournament_tests_and_notes(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (noted, note_edited, note_deleted) = (with(), with(), with());
    let (retired, player_retired, tested) = (with(), with(), with());
    let retested = with();
    Router::new()
        .route(
            &format!("{PREFIX}/tournaments/tests"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = tested.clone();
                add_a_test(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/tests/update"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = retested.clone();
                change_a_test(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = noted.clone();
                add_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes/edit"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = note_edited.clone();
                edit_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes/delete"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = note_deleted.clone();
                delete_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_retired.clone();
                archive_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/competitions/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = retired.clone();
                archive_a_competition(mediator, accounts, clock, request)
            }),
        )
        .merge(competition_contents(mediator, accounts, clock))
}

// A manager's note added to the tournament `{"tournament": "…"}` names by its id, by the account
// `"manager"` names: its `"title"`, and what it says, `"description"`, which is nothing where it
// is not text. Written at the moment `"at"` names, where it names one (`stamped`), so that which
// note is the newest is as the scenario set them up. Answered with its id, as `{"id": "…"}`.
async fn add_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(AddManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "title", "A title")?,
                described(&said),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A manager's note edited, as its manager edits it: the note `{"note": "…"}` names by its id, of
// the tournament `{"tournament": "…"}` names, to the `"title"` and the `"description"` the body
// says, read as adding one reads them, by the account `"manager"` names, at the moment `"at"`
// names. Answered with nothing.
async fn edit_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let edited = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(EditManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "note", "A note")?,
                needed(&said, "title", "A title")?,
                described(&said),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match edited.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A manager's note deleted, for good: the note `{"note": "…"}` names by its id, of the tournament
// `{"tournament": "…"}` names, by the account `"manager"` names, at the moment `"at"` names.
// Answered with nothing.
async fn delete_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let deleted = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(DeleteManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "note", "A note")?,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match deleted.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What a note says, as the control is sent it: nothing where it is not text.
fn described(said: &Value) -> &str {
    said.get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

// The notes of the tournament `?id=…` names, as a list of `{"title": "…", "description": "…"}`:
// none where it names no tournament. A failure to read them is a failure.
pub(super) async fn what_notes_a_tournament_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    match kept.notes_of(&asked_in(&request, "id")).await {
        Ok(notes) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            Value::from(notes).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}
