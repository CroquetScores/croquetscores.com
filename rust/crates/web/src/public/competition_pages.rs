//! What every competition's pages share, as `competitionPages.ts` is for the TypeScript site:
//! finding the competition, what is not a page and where an old address leads, the heading, the
//! section bar with the competition marked, and what is said under its results. Each view draws
//! only what is its own: so far a block's grid (block.rs), at the block's own address.
//!
//! Not here yet, each left for the feature that brings it: the three views offered beside the
//! heading, each at its own address, and the view a reader chose last kept in a cookie and shown
//! at the competition's own address, since a block's summary and its order of play are not yet
//! pages (blockSummary.feature, orderOfPlay.feature, and block.feature's two rules of its views);
//! and the printer beside them, with what cuts a wide grid into pieces for paper
//! (competitionPrint.feature).
//!
//! An archived competition and a slug no competition has are not pages, any more than a
//! tournament a reader is not sent to is. An address the tournament has moved on from leads to the
//! same page of the competition where the tournament is now.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_block_of_tournament::{
    BlockToRead, PublicBlockOfTournament,
};

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::block::grid;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    TournamentPage, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::site::website_of;

// A competition's own address, by the tournament's year, sport and name, and the competition's
// slug. The year is not held to being one by the route, as Fastify's pattern holds it, so the page
// says so itself.
const COMPETITION_PATH: &str = "/{year}/{sport}/{slug}/competitions/{competition}";

// What answers the page as one that is not there. A competition that is not a block is not yet a
// page of the Rust site's: knockouts and Swisses come with their own (knockout.feature,
// swiss.feature).
const NOT_THERE: &[&str] = &[
    "PublicBlockOfTournament.NoSuchTournament",
    "PublicBlockOfTournament.NoSuchCompetition",
    "PublicBlockOfTournament.NotABlock",
];

/// The router given, with the competitions' pages on it.
pub fn register_competition_pages(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        COMPETITION_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug, competition))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                competition_page(&pages, &mediator, &address, &competition, &parts).await
            },
        ),
    )
}

async fn competition_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    competition: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicBlockOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
            slug: competition.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    let rest = format!("/competitions/{competition}");
    if let Some(moved) = moved_on(tournament, address, &rest) {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let name = &asked.block.name;
    let body = format!(
        r#"          <h1 class="print-tournament visually-hidden">{}</h1>
          <div class="competition-heading" data-print="landscape">
            <h2 id="competition-heading">{}</h2>
          </div>
{}
{}"#,
        escape(&tournament.name),
        escape(name),
        grid(&asked, &speaking, &pages.assets),
        played_to_note(&asked, &speaking),
    );
    let here = format!("/{}{rest}", tournament.address);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: false,
            title: name,
            description: None,
            current_section: &here,
        },
        &body,
    );
    Ok(sent_page(&request.headers, drawn))
}

// What a block says under its results: that it is played as Advantage Golf Croquet, or of how many
// hoops its games are played to, where that is not the usual for the sport. A reader seeing every
// winning score under 26 cannot otherwise tell a competition played to 14 from one whose games
// were not played out. One played to the usual says nothing, as does one with no most.
fn played_to_note(asked: &BlockToRead, speaking: &Speaking<'_>) -> String {
    let block = &asked.block;
    // An Advantage competition says it is that instead, since each of its games has its own
    // targets and there is no number of hoops it is played to.
    if block.advantage {
        return format!(
            r#"          <p class="competition-advantage">{}</p>"#,
            escape(&speaking.say("competition.advantage", &HashMap::new()))
        );
    }
    match block.maximum_hoops {
        Some(hoops) if hoops != asked.usual_maximum_hoops => {
            let hoops = hoops.to_string();
            format!(
                r#"          <p class="competition-played-to">{}</p>"#,
                escape(&speaking.say(
                    "competition.playedTo",
                    &HashMap::from([("hoops", hoops.as_str())])
                ))
            )
        }
        _ => String::new(),
    }
}
