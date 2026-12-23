//! A tournament's Notes page: headed "Manager's Notes", every note its managers wrote listed by its
//! title, the most recently written first, each leading to its own page (note.rs) and saying how
//! long ago it was written (notes.feature). A note the reader has not read as it is now is marked
//! with a red asterisk, as the Notes section is on every page of the tournament while there is one
//! (`tournament_pages.rs`). A tournament with no notes says it has none. Its sections are the
//! tournament's, with Notes marked, and it needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_pages::public_manager_notes_of_tournament::PublicManagerNotesOfTournament;

use crate::languages::page_words::speaking_of;
use crate::page::layout::new_mark;
use crate::public::PublicPages;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::site_pages::read::reads_of;
use crate::public::tournaments::tournament_pages::{
    TournamentPage, ago, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::escape::escape;

// The page, by the tournament's year, sport and name. The year is not held to being one by the
// route, so the page says so itself.
const NOTES_PATH: &str = "/{year}/{sport}/{slug}/notes";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_notes_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        NOTES_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  asked: Result<Path<(String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                notes_page(&pages, &mediator, &address, &parts, requested_at).await
            },
        ),
    )
}

async fn notes_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    request: &Parts,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicManagerNotesOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure)
            if refused_as(
                &failure,
                &["PublicManagerNotesOfTournament.NoSuchTournament"],
            ) =>
        {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    // An address the tournament has moved on from leads to its notes where it is now, for good,
    // so that a link kept from before still works.
    if let Some(moved) = moved_on(tournament, address, "/notes") {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let read = reads_of(&request.headers).notes;
    let now = requested_at.moment();
    let notes = if asked.manager_notes.is_empty() {
        format!(
            r#"          <p class="notes-none">{}</p>"#,
            say("notes.none")
        )
    } else {
        let listed: Vec<String> = asked
            .manager_notes
            .iter()
            .map(|note| {
                let mark = if read.has_read(&note.id, note.changed_at) {
                    String::new()
                } else {
                    new_mark(&speaking)
                };
                format!(
                    r#"            <li class="note-listed"><a class="note-listed-title" href="/{}">{}</a>{mark} <span class="note-listed-ago">{}</span></li>"#,
                    escape(&note.address),
                    escape(&note.title),
                    ago(note.written_at, now, &speaking)
                )
            })
            .collect();
        format!(
            "          <ul class=\"notes\">\n{}\n          </ul>",
            listed.join("\n")
        )
    };
    let body = format!("          <h1>{}</h1>\n{notes}\n", say("notes.heading"));
    let title = format!(
        "{} - {}",
        speaking.say("notes.heading", &nothing),
        tournament.name
    );
    let here = format!("/{}/notes", tournament.address);
    let drawn = tournament_page_drawn(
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
    );
    Ok(sent_page(&request.headers, drawn))
}
