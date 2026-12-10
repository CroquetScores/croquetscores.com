//! What every competition's pages share, as `competitionPages.ts` is for the TypeScript site:
//! finding the competition, what is not a page and where an old address leads, the heading, the
//! section bar with the competition marked, the views offered, which view the competition's own
//! address shows, and what is said under its results. Each view draws only what is its own: so far
//! a block's grid (block.rs) and its summary (block_summary.rs).
//!
//! A reader keeps the view they chose until they choose another, as on the old site. Opening a
//! view at its own address is choosing it, and a competition's own address, where the section bar
//! and every other page lead, shows the view chosen last, or the grid where none has been. The
//! pages have no scripting, so the choice is kept in a cookie the server reads, as the theme is
//! (theme.rs), and it is one for every competition rather than one a competition, so that a reader
//! who wants the summary on a phone chooses it once.
//!
//! Not here yet, each left for the feature that brings it: the order of play, which is offered
//! once it is a page (orderOfPlay.feature, and with it block.feature's two rules of its views),
//! and until then a choice of it, made on the TypeScript site, reads as none; and
//! the printer beside the views, with what cuts a wide grid into pieces for paper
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
use axum::http::HeaderValue;
use axum::http::header::SET_COOKIE;
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_block_of_tournament::{
    BlockToRead, PublicBlockOfTournament,
};

use crate::cookies::decoded_cookie_of;
use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::block::grid;
use crate::public::block_summary::summary;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    TournamentPage, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::remembered_sorting::kept_for_a_year;
use crate::site::website_of;

// A competition's own address, by the tournament's year, sport and name, and the competition's
// slug. The year is not held to being one by the route, as Fastify's pattern holds it, so the page
// says so itself.
const COMPETITION_PATH: &str = "/{year}/{sport}/{slug}/competitions/{competition}";

/// A view of a competition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionView {
    /// Every result at once: a block's grid.
    Grid,
    /// A short table for a phone: a block's summary.
    Summary,
}

// A view as it is offered.
struct Offered {
    view: CompetitionView,
    // What the cookie calls it, as the TypeScript site does.
    name: &'static str,
    // Where it is found after the competition's own address.
    path: &'static str,
    // The words it is offered by.
    word: &'static str,
}

// Each view, in the order offered.
const VIEWS: &[Offered] = &[
    Offered {
        view: CompetitionView::Grid,
        name: "grid",
        path: "/grid",
        word: "competition.view.grid",
    },
    Offered {
        view: CompetitionView::Summary,
        name: "summary",
        path: "/summary",
        word: "competition.view.summary",
    },
];

// Named for the block, whose pages had views first, and kept so, since a reader's choice made then
// is still theirs.
const VIEW_COOKIE: &str = "blockView";

// What answers the page as one that is not there. A competition that is not a block is not yet a
// page of the Rust site's: knockouts and Swisses come with their own (knockout.feature,
// swiss.feature).
const NOT_THERE: &[&str] = &[
    "PublicBlockOfTournament.NoSuchTournament",
    "PublicBlockOfTournament.NoSuchCompetition",
    "PublicBlockOfTournament.NotABlock",
];

/// The router given, with the competitions' pages on it: each competition's own address, which
/// shows the view chosen last and chooses nothing, then each view at its own, which chooses it.
pub fn register_competition_pages(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let mut router = served(router, &pages, "", None);
    for offered in VIEWS {
        router = served(router, &pages, offered.path, Some(offered.view));
    }
    router
}

// The router given, with the competition's page at `path` after its own address on it, showing
// `view`, or where nothing is said, the view chosen last.
fn served(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
    path: &'static str,
    view: Option<CompetitionView>,
) -> Router<Arc<Mediator>> {
    let pages = Arc::clone(pages);
    router.route(
        &format!("{COMPETITION_PATH}{path}"),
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
                let asking = Asking {
                    address: &address,
                    competition: &competition,
                    path,
                    view,
                };
                competition_page(&pages, &mediator, &asking, &parts).await
            },
        ),
    )
}

// Which competition's page is asked for, and which view of it.
struct Asking<'a> {
    address: &'a str,
    competition: &'a str,
    path: &'a str,
    view: Option<CompetitionView>,
}

// The view the reader whose request is `request` chose last, or the grid where they have chosen
// none: a cookie that names no view offered means as much.
fn chosen_by(request: &Parts) -> CompetitionView {
    decoded_cookie_of(&request.headers, VIEW_COOKIE)
        .and_then(|written| VIEWS.iter().find(|offered| offered.name == written))
        .map_or(CompetitionView::Grid, |offered| offered.view)
}

// The views a competition offers, each leading to its own address after `here`, the one being
// read marked as such.
fn views_offered(here: &str, current: CompetitionView, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let each: Vec<String> = VIEWS
        .iter()
        .map(|offered| {
            format!(
                r#"              <li><a class="competition-view" href="{}"{}>{}</a></li>"#,
                escape(&format!("{here}{}", offered.path)),
                if offered.view == current {
                    r#" aria-current="page""#
                } else {
                    ""
                },
                escape(&speaking.say(offered.word, &nothing))
            )
        })
        .collect();
    format!(
        r#"          <nav class="competition-views" aria-label="{}">
            <ul>
{}
            </ul>
          </nav>"#,
        escape(&speaking.say("competition.views", &nothing)),
        each.join("\n")
    )
}

async fn competition_page(
    pages: &PublicPages,
    mediator: &Mediator,
    asking: &Asking<'_>,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicBlockOfTournament {
            website: website.host().to_owned(),
            address: asking.address.to_owned(),
            slug: asking.competition.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    let rest = format!("/competitions/{}", asking.competition);
    // An address the tournament has moved on from leads to the same view where it is now. It
    // chooses nothing until it is followed.
    if let Some(moved) = moved_on(
        tournament,
        asking.address,
        &format!("{rest}{}", asking.path),
    ) {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let name = &asked.block.name;
    let here = format!("/{}{rest}", tournament.address);
    let shown = asking.view.unwrap_or_else(|| chosen_by(request));
    let drawn_view = match shown {
        CompetitionView::Grid => grid(&asked, &speaking, &pages.assets),
        CompetitionView::Summary => summary(&asked, &speaking, &pages.assets),
    };
    let body = format!(
        r#"          <h1 class="print-tournament visually-hidden">{}</h1>
          <div class="competition-heading" data-print="landscape">
            <h2 id="competition-heading">{}</h2>
            <div class="competition-actions">
{}
            </div>
          </div>
{drawn_view}
{}"#,
        escape(&tournament.name),
        escape(name),
        views_offered(&here, shown, &speaking),
        played_to_note(&asked, &speaking),
    );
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
    let mut sent = sent_page(&request.headers, drawn);
    // Opening a view at its own address is choosing it.
    if let Some(chosen) = asking.view
        && let Some(offered) = VIEWS.iter().find(|offered| offered.view == chosen)
        && let Ok(cookie) = HeaderValue::from_str(&kept_for_a_year(VIEW_COOKIE, offered.name))
    {
        sent.headers_mut().append(SET_COOKIE, cookie);
    }
    Ok(sent)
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
