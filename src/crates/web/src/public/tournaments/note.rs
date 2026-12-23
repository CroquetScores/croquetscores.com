//! One of a tournament's notes, on a page of its own: headed by the tournament's name, as a
//! commentary's page is, with the note's title beneath it as a heading of the second level, its
//! description drawn from its Markdown beneath that, and how long ago it was written, and edited
//! where it has been (note.feature). The admin's Preview draws a note as this page does, by the
//! same drawing (markdown.rs), so that what a manager sees is what a reader will.
//!
//! Opening the page is reading the note: the reader's browser is told they have read it as it is
//! now (read.rs), and the section bar is drawn as what they have read is after it. It needs no
//! scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::LOCATION;
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_pages::public_manager_note_of_tournament::PublicManagerNoteOfTournament;

use crate::languages::page_words::speaking_of;
use crate::public::PublicPages;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::site_pages::read::{reads_of, with_read_kept};
use crate::public::tournaments::tournament_pages::{
    TournamentPage, ago, is_a_year, refused_as, tournament_page_drawn_having_read,
};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::escape::{encode_uri, escape};
use crate::writing::markdown::markdown_without_html;

// The page, by the tournament's year, sport and name, and the note's slug. The year is not held
// to being one by the route, so the page says so itself.
const NOTE_PATH: &str = "/{year}/{sport}/{slug}/notes/{note}";

// What answers the page as one that is not there.
const NOT_THERE: [&str; 2] = [
    "PublicManagerNoteOfTournament.NoSuchTournament",
    "PublicManagerNoteOfTournament.NoSuchManagerNote",
];

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_note_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        NOTE_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  asked: Result<Path<(String, String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug, note))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                note_page(&pages, &mediator, &address, note, &parts, requested_at).await
            },
        ),
    )
}

async fn note_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    slug: String,
    request: &Parts,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicManagerNoteOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
            slug,
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, &NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    let note = &asked.manager_note;
    // An address the tournament has moved on from leads to the note where it is now, for good, so
    // that a link kept from before still works. Encoded, since a slug keeps letters of any script.
    if tournament.address != address {
        let mut moved = StatusCode::MOVED_PERMANENTLY.into_response();
        if let Ok(location) = HeaderValue::from_str(&encode_uri(&format!("/{}", note.address))) {
            moved.headers_mut().insert(LOCATION, location);
        }
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let mut reads = reads_of(&request.headers);
    let (notes, kept) = reads.notes.remembering(&note.id, note.changed_at);
    reads.notes = notes;
    let now = requested_at.moment();
    let edited = note.last_edited_at.map_or_else(String::new, |edited_at| {
        format!(
            r#" <span class="note-edited">{} <span class="note-edited-ago">{}</span></span>"#,
            escape(&speaking.say("note.edited", &nothing)),
            ago(edited_at, now, &speaking)
        )
    });
    let description = note
        .description
        .as_deref()
        .map_or_else(String::new, |text| {
            format!(
                "          <div class=\"note-text\">{}</div>\n",
                markdown_without_html(text)
            )
        });
    let body = format!(
        "          <h1>{}</h1>\n          <h2 class=\"note-title\">{}</h2>\n{description}          <p class=\"note-about\"><span class=\"note-ago\">{}</span>{edited}</p>\n",
        escape(&tournament.name),
        escape(&note.title),
        ago(note.written_at, now, &speaking)
    );
    let title = format!("{} - {}", note.title, tournament.name);
    let here = format!("/{}/notes", tournament.address);
    let drawn = tournament_page_drawn_having_read(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: asked.played_by_teams,
            title: &title,
            description: None,
            current_section: &here,
        },
        &body,
        &reads,
    );
    Ok(with_read_kept(sent_page(&request.headers, drawn), kept))
}
