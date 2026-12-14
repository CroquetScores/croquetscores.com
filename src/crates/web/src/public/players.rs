//! A tournament's players' page, as `players.ts` is for the TypeScript site: every player of the
//! tournament who is not archived, in alphabetical order of their names, each shown as the
//! tournament's page shows a player and leading to their own page (players.feature). Its sections
//! are the tournament's, with Players marked.
//!
//! A tournament played by teams has no players of its own, only its teams', so it lists them team
//! by team under each team's name. An address the tournament has moved on from leads to its
//! players' page where it is now.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_players_of_tournament::{
    PublicPlayersOfTournament, TournamentPlayersToRead,
};

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    Marking, PlayerShown, TournamentPage, is_a_year, moved_on, player_shown, refused_as,
    tournament_page_drawn,
};
use crate::site::website_of;

// The page, by the tournament's year, sport and name. The year is not held to being one by the
// route, as Fastify's pattern holds it, so the page says so itself.
const PLAYERS_PATH: &str = "/{year}/{sport}/{slug}/players";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_players_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PLAYERS_PATH,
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
                players_page(&pages, &mediator, &address, &parts).await
            },
        ),
    )
}

async fn players_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicPlayersOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, &["PublicPlayersOfTournament.NoSuchTournament"]) => {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    if let Some(moved) = moved_on(tournament, address, "/players") {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let body = if asked.played_by_teams {
        teams(&asked)
    } else {
        players(pages, &asked, &speaking)
    };
    let here = format!("/{}/players", tournament.address);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: asked.played_by_teams,
            title: &tournament.name,
            description: None,
            current_section: &here,
        },
        &body,
    );
    Ok(sent_page(&request.headers, drawn))
}

// The tournament's own players, under a heading of "Players", each as the tournament's page shows
// a player, leading to their own page.
fn players(
    pages: &PublicPages,
    asked: &TournamentPlayersToRead,
    speaking: &Speaking<'_>,
) -> String {
    let nothing = HashMap::new();
    let listed = if asked.players.is_empty() {
        format!(
            r#"          <p class="players-none">{}</p>"#,
            escape(&speaking.say("players.none", &nothing))
        )
    } else {
        let each: Vec<String> = asked
            .players
            .iter()
            .map(|player| {
                let href = format!("/{}", player.address);
                format!(
                    r#"            <li class="player">{}</li>"#,
                    player_shown(
                        PlayerShown {
                            name: &player.name,
                            representing: player.representing.as_deref(),
                            handicap: player.handicap.as_deref(),
                            flag: player.flag.as_deref(),
                        },
                        "player",
                        speaking,
                        &pages.assets,
                        Marking {
                            href: Some(&href),
                            ..Marking::default()
                        },
                    )
                )
            })
            .collect();
        format!(
            "          <ul class=\"players\">\n{}\n          </ul>",
            each.join("\n")
        )
    };
    format!(
        "          <h2 class=\"players-heading\">{}</h2>\n{listed}",
        escape(&speaking.say("tournament.players", &nothing))
    )
}

// A tournament played by teams has no players of its own, only its teams', listed team by team
// under each team's name, with no heading of "Players" over them: the section bar says it already.
// A team's player is their name alone, leading to their own page, since their team is the heading
// above them.
fn teams(asked: &TournamentPlayersToRead) -> String {
    asked
        .teams
        .iter()
        .enumerate()
        .map(|(at, team)| {
            let players: Vec<String> = team
                .players
                .iter()
                .map(|player| {
                    format!(
                        r#"              <li class="player"><a class="player-name" href="/{}">{}</a></li>"#,
                        escape(&player.address),
                        escape(&player.name)
                    )
                })
                .collect();
            format!(
                r#"          <section class="players-team" aria-labelledby="players-team-{at}">
            <h3 class="players-team-name" id="players-team-{at}">{}</h3>
            <ul class="players">
{}
            </ul>
          </section>"#,
                escape(&team.name),
                players.join("\n")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
