//! A group of a tournament's tests has a page of how its teams stand, as `group.ts` draws it for
//! the TypeScript site (group.feature), at the tournament's address followed by "groups" and the
//! group's slug, as the old site had a page for each of its groups: a table as the tournament's
//! summary is (`team_summary.rs`), of the group's teams and tests alone, headed by the group's name,
//! and above it, in a row of their own, Summary and each of the group's tests. Its sections are the
//! tournament's, with the group marked.
//!
//! A slug no group makes is not a page, nor is a group of a Standard tournament or of one a reader
//! is not sent to. An address the tournament has moved on from leads to the group where it is now.

use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_group_of_tournament::PublicGroupOfTournament;
use croquetscores_application::operations::tournaments::tournament_for_readers::CompetitionOfTournament;

use crate::errors::{Failed, not_there};
use crate::language::speaking_of;
use crate::public::PublicPages;
use crate::public::team_summary::team_summary_table;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    TournamentPage, group_address, group_links, is_a_year, moved_on, refused_as,
    tournament_page_drawn,
};
use crate::site::website_of;

// The page, by the tournament's year, sport and name, and the group's slug. The year is not held
// to being one by the route, as Fastify's pattern holds it, so the page says so itself.
const GROUP_PATH: &str = "/{year}/{sport}/{slug}/groups/{group}";

// What answers the page as one that is not there.
const NOT_THERE: &[&str] = &[
    "PublicGroupOfTournament.NoSuchTournament",
    "PublicGroupOfTournament.NotPlayedByTeams",
    "PublicGroupOfTournament.NoSuchGroup",
];

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_group_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        GROUP_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug, group))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                group_page(&pages, &mediator, &address, &group, &parts).await
            },
        ),
    )
}

async fn group_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    group: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicGroupOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
            group: group.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.summary.tournament;
    let here = group_address(&tournament.address, &asked.group.slug);
    if let Some(moved) = moved_on(
        tournament,
        address,
        &format!("/groups/{}", asked.group.slug),
    ) {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let tests: Vec<&CompetitionOfTournament> = asked.tests.iter().collect();
    let body = format!(
        "{}\n{}",
        group_links(&tournament.address, &asked.group, &tests, &here, &speaking),
        team_summary_table(&asked.group.name, &asked.summary, &speaking)
    );
    let title = format!("{} - {}", asked.group.name, tournament.name);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: true,
            title: &title,
            description: None,
            current_section: &here,
        },
        &body,
    );
    Ok(sent_page(&request.headers, drawn))
}
