//! A tournament's rankings, at its address followed by "rankings": the file the world rankings
//! are sent where it counts towards them (rankings.feature), and otherwise a page that says
//! there are none and why. A file and not a page, so opening it saves it: a text file for
//! Association Croquet (`rankings_text_file.rs`) and a spreadsheet for Golf Croquet and American
//! 6 Wicket (`rankings_workbook.rs`), each as that sport's rankings officers read them. Golf
//! Croquet's has a second address, "rankings2", whose spreadsheet has the day of each game in a
//! column more (`rankings_workbook.feature`).
//!
//! An address the tournament has moved on from leads to the same address where it is now, whether
//! it is a file or a page.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, LOCATION};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_pages::public_rankings_of_tournament::{
    PublicRankingsOfTournament, Rankings, RankingsToRead, WhyNoRankings,
};

use crate::languages::page_words::speaking_of;
use crate::page::layout::{Frame, Shell, Tournament, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::tournaments::rankings_text_file::rankings_text_file;
use crate::public::tournaments::rankings_workbook::rankings_workbook;
use crate::public::tournaments::tournament_pages::{is_a_year, refused_as};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::serving::errors::{Failed, encode_uri_component, not_there};
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::{encode_uri, escape};

// The file, by the tournament's year, sport and name. The year is not held to being one by the
// route, so the page says so itself.
const RANKINGS_PATH: &str = "/{year}/{sport}/{slug}/rankings";
const RANKINGS_WITH_DAYS_PATH: &str = "/{year}/{sport}/{slug}/rankings2";

/// The tournament's name as a file's, with `extension` after it. A file name cannot have
/// `"<>|:*?\/`, nor any control character, so each is a hyphen.
#[must_use]
pub fn file_name_of(name: &str, extension: &str) -> String {
    let named: String = name
        .chars()
        .map(|letter| {
            if letter < '\u{20}' || "\"<>|:*?\\/".contains(letter) {
                '-'
            } else {
                letter
            }
        })
        .collect();
    format!("{named}{extension}")
}

// A header cannot carry a name outside Latin-1 as it is, so it is given twice: plainly for what
// cannot read the second, and encoded for what can.
fn disposition_of(file_name: &str) -> String {
    let plain: String = file_name
        .encode_utf16()
        .map(|unit| match unit {
            0x22 => '\'',
            0x20..=0x7e => char::from(u8::try_from(unit).unwrap_or(b'_')),
            _ => '_',
        })
        .collect();
    format!(
        "attachment; filename=\"{plain}\"; filename*=UTF-8''{}",
        encode_uri_component(file_name)
    )
}

/// The router given, with both addresses on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_rankings(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let mut router = router;
    for (path, file) in [
        (RANKINGS_PATH, "rankings"),
        (RANKINGS_WITH_DAYS_PATH, "rankings2"),
    ] {
        let pages = Arc::clone(pages);
        router = router.route(
            path,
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
                    rankings(&pages, &mediator, &address, file, &parts).await
                },
            ),
        );
    }
    router
}

// The rankings as the file their sport's rankings officers read: a text file for Association
// Croquet, and a workbook for the others.
fn file_sent(asked: &RankingsToRead, file: &str) -> Response {
    let (content, content_type, extension) = if asked.sport == "ac" {
        (
            rankings_text_file(asked).unwrap_or_default().into_bytes(),
            "text/plain; charset=us-ascii",
            ".txt",
        )
    } else {
        (
            rankings_workbook(asked, file == "rankings2").unwrap_or_default(),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ".xlsx",
        )
    };
    let mut sent = Response::new(Body::from(content));
    let headers = sent.headers_mut();
    // Never cached by whatever sits between, since what it holds changes with every score
    // entered.
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Ok(disposition) =
        HeaderValue::from_str(&disposition_of(&file_name_of(&asked.name, extension)))
    {
        headers.insert(CONTENT_DISPOSITION, disposition);
    }
    sent
}

async fn rankings(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    file: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let extensions = &request.extensions;
    let website = website_of(extensions);
    let asked = match mediator
        .query(PublicRankingsOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, &["PublicRankingsOfTournament.NoSuchTournament"]) => {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };
    // The day of each game is Golf Croquet's rankings officers' to have, so for another sport
    // this address is none, rather than the same file.
    if file == "rankings2" && asked.sport != "gc" {
        return Ok(not_there());
    }
    // Encoded, since a slug keeps letters of any script and a Location outside Latin-1 is
    // refused.
    if asked.address != address {
        let mut moved = StatusCode::MOVED_PERMANENTLY.into_response();
        if let Ok(location) =
            HeaderValue::from_str(&encode_uri(&format!("/{}/{file}", asked.address)))
        {
            moved.headers_mut().insert(LOCATION, location);
        }
        return Ok(moved);
    }

    let why = match asked.rankings {
        Rankings::Available { .. } => return Ok(file_sent(&asked, file)),
        Rankings::NotAvailable(why) => why,
    };

    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let title = speaking.say("rankings.notAvailable", &nothing);
    let because = match why {
        WhyNoRankings::Sport => "rankings.notAvailable.sport",
        WhyNoRankings::NotCounted => "rankings.notAvailable.notCounted",
    };
    let body = format!(
        r#"          <h1>{}</h1>
          <p class="rankings-tournament">{}</p>
          <p class="rankings-why">{}</p>"#,
        escape(&title),
        escape(&asked.name),
        escape(&speaking.say(because, &nothing)),
    );
    let path = request
        .uri
        .path_and_query()
        .map_or(request.uri.path(), |written| written.as_str());
    let html = render(
        &pages.assets,
        &Shell {
            title: &title,
            description: None,
            header_title: None,
            tournament: Some(Tournament {
                name: &asked.name,
                address: &asked.address,
                subtitle: None,
            }),
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: None,
            this_year: crate::requests::requested_at::this_year_of(extensions),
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
    Ok(sent_page(&request.headers, html))
}
