//! A player's page: their games, the most recently added first, each said as they played it, and
//! the competitions they are entered in, the last of the tournament's first (player.feature). Its
//! sections are the tournament's, with Players marked, since a player is one of the tournament's
//! players.
//!
//! A player of a tournament played by teams is one of a team's, and their competitions are the
//! tests their team plays in, each said as the section bar says it. A player who is archived, a
//! player of an archived team, and a slug no player has are not pages, any more than a tournament a
//! reader is not sent to is. An address the tournament has moved on from leads to the player where
//! the tournament is now.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::{
    GameOfPlayer, GameResult, PublicPlayerOfTournament,
};

use crate::languages::page_words::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::tournaments::tournament_pages::{
    TournamentPage, competition_named, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::escape::escape;

// The page, by the tournament's year, sport and name, and the player's slug. The year is not held
// to being one by the route, so the page says so itself.
const PLAYER_PATH: &str = "/{year}/{sport}/{slug}/players/{player}";

// What answers the page as one that is not there.
const NOT_THERE: &[&str] = &[
    "PublicPlayerOfTournament.NoSuchTournament",
    "PublicPlayerOfTournament.NoSuchPlayer",
];

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_player_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PLAYER_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug, player))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                player_page(&pages, &mediator, &address, &player, &parts).await
            },
        ),
    )
}

async fn player_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    player: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicPlayerOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
            slug: player.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    if let Some(moved) = moved_on(tournament, address, &format!("/players/{player}")) {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let games = if asked.games.is_empty() {
        format!(
            r#"              <p class="player-games-none">{}</p>"#,
            escape(&say("player.noGames"))
        )
    } else {
        let each: Vec<String> = asked
            .games
            .iter()
            .map(|each| game(each, &speaking))
            .collect();
        format!(
            "              <ol class=\"player-games-list\">\n{}\n              </ol>",
            each.join("\n")
        )
    };
    let competitions = if asked.entered.is_empty() {
        format!(
            r#"              <p class="player-competitions-none">{}</p>"#,
            escape(&say("player.noCompetitions"))
        )
    } else {
        let each: Vec<String> = asked
            .entered
            .iter()
            .map(|competition| {
                format!(
                    r#"                <li><a class="player-competition" href="/{}">{}</a></li>"#,
                    escape(&competition.address),
                    escape(&competition_named(competition, &speaking))
                )
            })
            .collect();
        format!(
            "              <ul class=\"player-competitions-list\">\n{}\n              </ul>",
            each.join("\n")
        )
    };
    let body = format!(
        r#"          <h1>{}</h1>
          <div class="player-page">
            <section class="player-games" aria-labelledby="player-games-heading">
              <h2 id="player-games-heading">{}</h2>
{games}
            </section>
            <section class="player-competitions" aria-labelledby="player-competitions-heading">
              <h2 id="player-competitions-heading">{}</h2>
{competitions}
            </section>
          </div>"#,
        escape(&asked.name),
        escape(&say("player.games")),
        escape(&say("player.competitions")),
    );
    let here = format!("/{}/players", tournament.address);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: asked.played_by_teams,
            title: &asked.name,
            description: None,
            current_section: &here,
        },
        &body,
    );
    Ok(sent_page(&request.headers, drawn))
}

// A game as the player played it: what they did, to whom, and the score, theirs first, as "beat
// Alex Another 26 to 17". The opponent leads to their own page, and a team's player is followed by
// their team's short name in brackets, as "Kim Keeper (ENG)", since a reader of a test knows a team
// by it. A game that counts for nothing is struck through, and said to be withdrawn for whatever
// reads the page aloud, as the tournament's page says it.
fn game(played: &GameOfPlayer, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let result = match played.result {
        GameResult::Won => "player.beat",
        GameResult::Lost => "player.lostTo",
        GameResult::Drawn => "player.drewWith",
    };
    let said = if played.withdrawn {
        format!(
            r#" <span class="visually-hidden">{}</span>"#,
            escape(&speaking.say("block.gameWithdrawn", &nothing))
        )
    } else {
        String::new()
    };
    let team = played
        .opponent
        .team
        .as_ref()
        .map_or_else(String::new, |team| {
            format!(
                r#" <span class="player-game-team">({})</span>"#,
                escape(team)
            )
        });
    let score = speaking.say(
        "player.score",
        &HashMap::from([
            ("score", played.score.as_str()),
            ("opponent", played.opponent_score.as_str()),
        ]),
    );
    format!(
        r#"                <li class="player-game"{}><span class="player-game-result">{}</span> <a class="player-game-opponent" href="/{}">{}</a>{team} <span class="player-game-score">{}</span>{said}</li>"#,
        if played.withdrawn {
            " data-withdrawn"
        } else {
            ""
        },
        escape(&speaking.say(result, &nothing)),
        escape(&played.opponent.address),
        escape(&played.opponent.name),
        escape(&score),
    )
}
