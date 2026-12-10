//! A tournament's page, as `tournament.ts` is for the TypeScript site: every game played in it
//! that is in use, the most recently added first, each as the winner on one line and the loser on
//! the next, with the competition it was played in and how long ago it was added beside them,
//! under a heading of "Recent" (tournament.feature). It does not name the tournament, since the
//! header already does. Its sections are the tournament's (tournament_pages.rs).
//!
//! It needs no scripting. How long ago is worked out as the page is drawn, by the server's clock,
//! so it is as true as the page is fresh.
//!
//! Opening it remembers that the reader's device visited the tournament, for the home page to list
//! (visited_tournaments.rs).

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::games_of_tournament::{
    GameOfTournament, GamesOfTournament,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::assets::Assets;
use crate::dates::dated_with_year;
use crate::errors::{Failed, not_there};
use crate::escape::{encode_uri, escape};
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, Tournament, render};
use crate::public::PublicPages;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{GameShown, game_shown, sections_of};
use crate::reader::{has_password, reader_known, signed_in};
use crate::requested_at::RequestedAt;
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;
use crate::visited_tournaments::visit_remembered;

// The page, by its year, its sport and its name. The year is not held to being one by the route,
// as Fastify's pattern holds it, so the page says so itself.
const TOURNAMENT_PATH: &str = "/{year}/{sport}/{slug}";

/// The router given, with the page on it.
pub fn register_tournament_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        TOURNAMENT_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String)>, PathRejection>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                // An address whose escapes are no text names no tournament.
                let Ok(Path((year, sport, slug))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                tournament_page(&pages, &mediator, &address, requested_at, &parts).await
            },
        ),
    )
}

// A year is four digits, the first not a nought, as it is in a tournament's address. Anything
// else is not this page, as it is not the TypeScript site's.
fn is_a_year(written: &str) -> bool {
    let digits = written.as_bytes();
    digits.len() == 4 && digits.iter().all(u8::is_ascii_digit) && digits.first() != Some(&b'0')
}

async fn tournament_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    let extensions = &request.extensions;
    let website = website_of(extensions);
    let asked = match mediator
        .query(GamesOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        // No tournament a reader is sent to is at the address, which is a page that is not there.
        Err(failure)
            if failure.downcast_ref::<Refused>().map(Refused::code)
                == Some("GamesOfTournament.NoSuchTournament") =>
        {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    // An address the tournament has moved on from leads to where it is now, for good, so that a
    // link kept from before still works. Encoded, since a slug keeps letters of any script.
    if tournament.address != address {
        return Ok(moved_to(&encode_uri(&format!("/{}", tournament.address))));
    }

    let speaking = speaking_of(extensions);
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let sections = sections_of(tournament, asked.played_by_teams, &speaking);
    let now = requested_at.moment();
    let games = if asked.games.is_empty() {
        format!(
            r#"          <p class="games-none">{}</p>"#,
            escape(&say("tournament.none"))
        )
    } else {
        let listed: Vec<String> = asked
            .games
            .iter()
            .map(|each| game(each, now, &speaking, &pages.assets))
            .collect();
        format!(
            "          <ol class=\"games games-recent\">\n{}\n          </ol>",
            listed.join("\n")
        )
    };
    let body = format!(
        "          <h2 class=\"games-heading\">{}</h2>\n{games}",
        escape(&say("tournament.recent"))
    );
    let description = shortened(
        &[
            tournament.name.clone(),
            say(&format!("sport.{}", asked.sport)),
            say(&format!("country.{}", asked.country)),
            dated_with_year(&asked.starts, &asked.finishes, speaking.language.tag),
        ]
        .join(", "),
    );
    let here = format!("/{}", tournament.address);
    let path = request
        .uri
        .path_and_query()
        .map_or(request.uri.path(), |written| written.as_str());
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &tournament.name,
            description: Some(&description),
            header_title: None,
            tournament: Some(Tournament {
                name: &tournament.name,
                address: &tournament.address,
                subtitle: tournament.subtitle.as_deref(),
            }),
            sections: Some(&sections),
            current_section: Some(&here),
            secondary: None,
            styles: None,
            current_path: None,
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website.is_try(),
            path,
            frame: Frame::Panel,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    // Remembered by the address it is found at now, once the reader is where they are going, and
    // not by the old one they followed to get here.
    let mut sent = sent_page(&request.headers, drawn);
    if let Ok(cookie) = HeaderValue::from_str(&visit_remembered(&request.headers, address)) {
        sent.headers_mut().append(SET_COOKIE, cookie);
    }
    Ok(sent)
}

// A game as every page of a tournament that lists games shows it, with the competition it was
// played in beside the winner, since the tournament's games are of every competition.
fn game(
    played: &GameOfTournament,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let beside = format!(
        r#"<a href="/{}">{}</a>"#,
        escape(&played.competition.address),
        escape(&played.competition.name)
    );
    game_shown(
        &GameShown {
            winner: &played.winner,
            winner_score: &played.winner_score,
            loser: &played.loser,
            loser_score: &played.loser_score,
            drawn: played.drawn,
            withdrawn: played.withdrawn,
            added_at: Some(played.added_at),
        },
        Some(&beside),
        now,
        speaking,
        assets,
        false,
    )
}

// Sent on to `location` for good, as an address moved on from is.
fn moved_to(location: &str) -> Response {
    let mut response = StatusCode::MOVED_PERMANENTLY.into_response();
    if let Ok(location) = HeaderValue::from_str(location) {
        response.headers_mut().insert(LOCATION, location);
    }
    response
}

// The most characters a description has, which is as many as a search result shows whole.
const MOST_CHARACTERS_IN_A_DESCRIPTION: usize = 160;

// A description, no longer than a search result shows whole: shortened at a word, with an
// ellipsis, where it would be longer, so that what is shown is never a word cut in half
// (pageDescription.feature). Counted in UTF-16 units, as the TypeScript site counts a string, so
// that the two cut a description in the same place.
fn shortened(text: &str) -> String {
    let trimmed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let units: Vec<u16> = trimmed.encode_utf16().collect();
    if units.len() <= MOST_CHARACTERS_IN_A_DESCRIPTION {
        return trimmed;
    }
    // Room is left for the ellipsis, and the cut is at the last space before it.
    let room = &units[..MOST_CHARACTERS_IN_A_DESCRIPTION - 1];
    let at = room.iter().rposition(|unit| *unit == u16::from(b' '));
    let kept = match at {
        Some(at) if at > 0 => &room[..at],
        _ => room,
    };
    format!("{}…", String::from_utf16_lossy(kept).trim_end())
}
