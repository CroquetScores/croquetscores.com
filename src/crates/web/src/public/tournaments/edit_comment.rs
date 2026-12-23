//! A comment's own pages, where the commentary's writer edits it or deletes it
//! (`edit_comment.feature`): at the commentary's address followed by "comments", the comment id's
//! own characters and "edit", so that the address says which comment it is whatever the comment
//! says. The edit page holds what the comment says now in a box four lines tall, as the box a
//! comment is written in is. A sound edit is kept and the writer taken back to the commentary; one
//! refused is said beneath the box with what was typed put back.
//!
//! A comment is deleted from the trash can beside it on the commentary, which asks first in a modal
//! dialog where there is scripting (commentary.rs); where there is none, the trash can leads to the
//! page at "delete" instead, which asks the same, and only a delete confirmed there takes the
//! comment away. Calling it off goes back to the commentary.
//!
//! Only the commentary's writer has these pages. A reader not signed in is sent to sign in; anybody
//! else is answered as though they were not there, as they are not for them, and so is a comment
//! that has been deleted.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::commentaries::delete_comment::DeleteComment;
use croquetscores_application::operations::commentaries::edit_comment::EditComment;
use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::{
    PublicComment, TournamentCommentaryToRead,
};

use crate::languages::page_words::speaking_of;
use crate::page::form::typed_in;
use crate::public::PublicPages;
use crate::public::accounts::profile::{account_forgotten, to_sign_in};
use crate::public::tournaments::commentary::{
    COMMENT_BODY_LIMIT, COMMENT_SCRIPT, COMMENTARY_PATH, CommentBox, comment_box, comment_path,
    commentary_of, commentary_refused, delete_path_of, gone_since_asked, messages_of,
};
use crate::public::tournaments::tournament_pages::{TournamentPage, tournament_page_drawn};
use crate::readers::reader::reader_of;
use crate::requests::body::said_in_up_to;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};
use crate::writing::escape::{encode_uri, escape};
use crate::writing::markdown::comment_drawn;

type CommentAsked = (String, String, String, String, String);

// The commentary and the comment the address names, where the reader writes the commentary and the
// comment is still in it; nothing otherwise.
async fn found_for(
    mediator: &Mediator,
    request: &Parts,
    (year, sport, slug, commentary, comment): &CommentAsked,
) -> Result<Option<(TournamentCommentaryToRead, PublicComment)>, Failed> {
    let asked = (
        year.clone(),
        sport.clone(),
        slug.clone(),
        commentary.clone(),
    );
    let Some(found) = commentary_of(mediator, request, &asked).await? else {
        return Ok(None);
    };
    if !found.commentary.written_by_reader {
        return Ok(None);
    }
    let wanted = format!("comment/{comment}");
    let Some(comment) = found
        .commentary
        .comments
        .iter()
        .find(|each| each.id == wanted)
        .cloned()
    else {
        return Ok(None);
    };
    Ok(Some((found, comment)))
}

// A page of the comment's, `body` under the tournament's name and the commentary's title, which
// leads back to it, answered with `status`. The writer's own, and holding what they typed when
// refused.
fn show(
    pages: &PublicPages,
    request: &Parts,
    asked: &TournamentCommentaryToRead,
    title: &str,
    body: &str,
    status: StatusCode,
) -> Response {
    let body = format!(
        "          <h1>{}</h1>\n          <h2 class=\"commentary-title\"><a href=\"/{}\">{}</a></h2>\n{body}",
        escape(&asked.tournament.name),
        escape(&asked.commentary.address),
        escape(&asked.commentary.title)
    );
    let here = format!("/{}/commentaries", asked.tournament.address);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament: &asked.tournament,
            played_by_teams: asked.played_by_teams,
            title,
            description: None,
            current_section: &here,
        },
        &body,
    );
    let kept = if status == StatusCode::OK {
        "private, no-cache"
    } else {
        "no-store"
    };
    (
        status,
        [
            (CACHE_CONTROL, kept),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

fn edit_page(
    pages: &PublicPages,
    request: &Parts,
    (asked, comment): &(TournamentCommentaryToRead, PublicComment),
    typed: &str,
    messages: &[String],
    status: StatusCode,
) -> Response {
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let title = speaking.say("editComment.title", &nothing);
    let submit = speaking.say("editComment.save", &nothing);
    let body = format!(
        "          <h3 class=\"comment-heading\">{}</h3>\n{}{COMMENT_SCRIPT}",
        escape(&title),
        comment_box(
            &speaking,
            &CommentBox {
                action: &comment_path(&asked.commentary, comment),
                submit: &submit,
                typed,
                messages,
                in_place: false,
            },
        )
    );
    show(pages, request, asked, &title, &body, status)
}

// Back to the commentary, once a comment is edited or deleted. Encoded, since a slug keeps letters
// of any script.
fn back_to(asked: &TournamentCommentaryToRead) -> Response {
    (
        StatusCode::SEE_OTHER,
        [(
            LOCATION,
            encode_uri(&format!("/{}", asked.commentary.address)),
        )],
    )
        .into_response()
}

/// The router given, with the comment's pages on it: editing it, and deleting it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_edit_comment_pages(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let comment = format!("{COMMENTARY_PATH}/comments/{{comment}}");
    let (edit_shown, edit_sent, delete_shown) =
        (Arc::clone(pages), Arc::clone(pages), Arc::clone(pages));
    router
        .route(
            &format!("{comment}/edit"),
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<CommentAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    if reader_of(&parts.extensions).is_none() {
                        return Ok(to_sign_in(&parts));
                    }
                    let Some(found) = found_for(&mediator, &parts, &asked).await? else {
                        return Ok(not_there());
                    };
                    let typed = found.1.text.clone();
                    Ok::<_, Failed>(edit_page(
                        &edit_shown,
                        &parts,
                        &found,
                        &typed,
                        &[],
                        StatusCode::OK,
                    ))
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    edit(&edit_sent, &mediator, &asked, request, requested_at).await
                },
            ),
        )
        .route(
            &format!("{comment}/delete"),
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<CommentAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    asking_to_delete(&delete_shown, &mediator, &asked, &parts).await
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    delete(&mediator, &asked, &parts, requested_at).await
                },
            ),
        )
}

async fn edit(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentAsked,
    request: Request,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let Some(reader) = reader_of(&parts.extensions) else {
        return Ok(to_sign_in(&parts));
    };
    let Some(found) = found_for(mediator, &parts, asked).await? else {
        return Ok(not_there());
    };
    let typed = typed_in(&said_in_up_to(&parts.headers, body, COMMENT_BODY_LIMIT).await?)
        .get("text")
        .cloned()
        .unwrap_or_default();
    let (commentary, comment) = (&found.0, &found.1);
    let Err(failure) = mediator
        .send(EditComment::new(
            reader.value(),
            commentary.id.as_str(),
            commentary.commentary.id.as_str(),
            comment.id.as_str(),
            typed.as_str(),
            requested_at.moment(),
        ))
        .await
    else {
        return Ok(back_to(commentary));
    };
    if account_forgotten(&failure) {
        return Ok(to_sign_in(&parts));
    }
    if commentary_refused(&failure) || gone_since_asked(&failure) {
        return Ok(not_there());
    }
    let Some(messages) = messages_of(&failure, &speaking_of(&parts.extensions)) else {
        return Err(Failed(failure));
    };
    Ok(edit_page(
        pages,
        &parts,
        &found,
        &typed,
        &messages,
        StatusCode::UNPROCESSABLE_ENTITY,
    ))
}

async fn asking_to_delete(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentAsked,
    request: &Parts,
) -> Result<Response, Failed> {
    if reader_of(&request.extensions).is_none() {
        return Ok(to_sign_in(request));
    }
    let Some((commentary, comment)) = found_for(mediator, request, asked).await? else {
        return Ok(not_there());
    };
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let title = speaking.say("deleteComment.title", &nothing);
    let body = format!(
        "          <h3 class=\"comment-heading\">{}</h3>\n          <p class=\"delete-question\">{}</p>\n          <div class=\"comment-text delete-comment\">{}</div>\n          <form class=\"delete-form\" method=\"post\" action=\"{}\">\n            <button class=\"button button-submit\" type=\"submit\">{}</button>\n          </form>\n          <p class=\"delete-keep\"><a href=\"/{}\">{}</a></p>",
        say("deleteComment.title"),
        say("deleteComment.question"),
        comment_drawn(&comment.text),
        escape(&delete_path_of(&commentary.commentary, &comment)),
        say("deleteComment.confirm"),
        escape(&commentary.commentary.address),
        say("deleteComment.keep")
    );
    Ok(show(
        pages,
        request,
        &commentary,
        &title,
        &body,
        StatusCode::OK,
    ))
}

async fn delete(
    mediator: &Mediator,
    asked: &CommentAsked,
    request: &Parts,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let Some(reader) = reader_of(&request.extensions) else {
        return Ok(to_sign_in(request));
    };
    let Some((commentary, comment)) = found_for(mediator, request, asked).await? else {
        return Ok(not_there());
    };
    let Err(failure) = mediator
        .send(DeleteComment::new(
            reader.value(),
            commentary.id.as_str(),
            commentary.commentary.id.as_str(),
            comment.id.as_str(),
            requested_at.moment(),
        ))
        .await
    else {
        return Ok(back_to(&commentary));
    };
    if account_forgotten(&failure) {
        return Ok(to_sign_in(request));
    }
    if commentary_refused(&failure) || gone_since_asked(&failure) {
        return Ok(not_there());
    }
    Err(Failed(failure))
}
