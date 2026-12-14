//! A tournament's commentaries page, as `commentaries.ts` is for the TypeScript site and the old
//! site's was: headed "Commentary", every commentary on it listed as its title by its writer, the
//! most recently started first, then a button to start a new commentary (commentaries.feature). The
//! button is a link drawn as one, so it needs no scripting, and it is offered to anybody, since a
//! reader not signed in is asked to sign in where it leads. A commentary the reader has not read as
//! it is now is marked with a red asterisk, as the Commentary section is on every page of the
//! tournament while there is one (`tournament_pages.rs`). Its sections are the tournament's, with
//! Commentary marked.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_commentaries_of_tournament::PublicCommentariesOfTournament;

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::speaking_of;
use crate::layout::new_mark;
use crate::public::PublicPages;
use crate::public::read::reads_of;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    TournamentPage, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::site::website_of;

// The page, by the tournament's year, sport and name. The year is not held to being one by the
// route, as Fastify's pattern holds it, so the page says so itself.
const COMMENTARIES_PATH: &str = "/{year}/{sport}/{slug}/commentaries";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_commentaries_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        COMMENTARIES_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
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
                commentaries_page(&pages, &mediator, &address, &parts).await
            },
        ),
    )
}

async fn commentaries_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicCommentariesOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure)
            if refused_as(
                &failure,
                &["PublicCommentariesOfTournament.NoSuchTournament"],
            ) =>
        {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    // An address the tournament has moved on from leads to its commentaries where it is now, for
    // good, so that a link kept from before still works.
    if let Some(moved) = moved_on(tournament, address, "/commentaries") {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let read = reads_of(&request.headers).commentaries;
    // As the old site listed them, a list that is empty where there are none, saying nothing of it.
    let listed: Vec<String> = asked
        .commentaries
        .iter()
        .map(|commentary| {
            let mark = if read.has_read(&commentary.id, commentary.changed_at) {
                String::new()
            } else {
                new_mark(&speaking)
            };
            format!(
                r#"            <li class="commentary-listed"><a href="/{}"><span class="commentary-listed-title">{}</span> {} <span class="commentary-listed-writer">{}</span></a>{mark}</li>"#,
                escape(&commentary.address),
                escape(&commentary.title),
                say("commentaries.by"),
                escape(&commentary.writer)
            )
        })
        .collect();
    let body = format!(
        "          <h1>{}</h1>\n          <ul class=\"commentaries\">\n{}\n          </ul>\n          <p class=\"commentaries-start\"><a class=\"button button-submit\" href=\"/{}/commentaries/create\">{}</a></p>\n",
        say("tournament.commentary"),
        listed.join("\n"),
        escape(&tournament.address),
        say("commentaries.start")
    );
    let title = format!(
        "{} - {}",
        speaking.say("tournament.commentary", &nothing),
        tournament.name
    );
    let here = format!("/{}/commentaries", tournament.address);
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
