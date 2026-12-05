//! The sitemap: one file listing the pages a search engine should find, at `/sitemap.xml`, or an
//! index of files of their own where there are more pages than a search engine reads from one
//! (sitemap.feature). Only for a website that is found; anywhere else it is a page that is not
//! there, since a list of what to find on a website that is not to be found would say the
//! opposite of the robots file.
//!
//! Every address is made from the website's own and never from the request's host, which is
//! whatever its sender wrote.
//!
//! Whether a website is found is decided here, from the setting and the website the request was
//! placed on (site.rs), as `isWelcomed` decides it in `searchEngines.ts`. The Rust site has only
//! the reading of that setting so far, and the robots file and the header that also ask it come
//! with the item that converts what the running site answers of search engines, which is where
//! the asking is to be shared from once there are two to share it.
//!
//! Nothing serves the Rust site yet, so the composition root neither mounts this nor registers
//! what it asks: whatever first serves the site mounts it beneath the placing of requests, and
//! registers `AddressesOfWebsiteHandler` over the Postgres `TournamentsByWebsite` beside it, or
//! every sitemap is a failure.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::addresses_of_website::AddressesOfWebsite;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::escape::escape;
use crate::site::{served_as_of, website_of};

/// The most addresses a search engine reads from one sitemap.
pub const MOST_ADDRESSES_IN_A_SITEMAP: usize = 50_000;

const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
const NAMESPACE: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";

/// The pages to list for the tournaments at `addresses`, each written as `2026/ac/spring-open`:
/// the home page, each year with a tournament, each sport in a year with one, and each
/// tournament, each once and in an order that does not change while nothing does. A tournament's
/// own sections are not listed: a search for a player's name is answered by the tournament.
#[must_use]
pub fn pages_of(addresses: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut pages = Vec::new();
    let mut add = |page: String| {
        if seen.insert(page.clone()) {
            pages.push(page);
        }
    };
    add("/".to_owned());
    for address in addresses {
        let mut parts = address.split('/');
        let (Some(year), Some(sport)) = (parts.next(), parts.next()) else {
            continue;
        };
        add(format!("/{year}"));
        add(format!("/{year}/{sport}"));
        add(format!("/{address}"));
    }
    pages
}

/// The router given, with the sitemap at `/sitemap.xml` and, where it is an index, the sitemaps
/// it names at `/sitemap-1.xml` and on. Each reads the website from where the request was placed,
/// so [`crate::site::place_requests`] is laid over it.
pub fn register_sitemap(
    router: Router<Arc<Mediator>>,
    search_engines_welcome: bool,
) -> Router<Arc<Mediator>> {
    router
        .route(
            "/sitemap.xml",
            get(move |state, parts| sitemap(state, parts, search_engines_welcome)),
        )
        .route(
            // The router takes no more than a parameter at the end of a segment, so the number is read
            // from what follows the dash, `.xml` and all.
            "/sitemap-{part}",
            get(move |state, part, parts| sitemap_part(state, part, parts, search_engines_welcome)),
        )
}

async fn sitemap(
    State(mediator): State<Arc<Mediator>>,
    parts: Parts,
    search_engines_welcome: bool,
) -> Response {
    if !is_welcomed(&parts, search_engines_welcome) {
        return not_there();
    }
    let origin = served_as_of(&parts.extensions).address();
    let pages = match pages_asked(&mediator, &parts).await {
        Ok(pages) => pages,
        Err(answer) => return *answer,
    };
    if pages.len() <= MOST_ADDRESSES_IN_A_SITEMAP {
        return send(urlset(&origin, &pages));
    }
    send(index(
        &origin,
        pages.len().div_ceil(MOST_ADDRESSES_IN_A_SITEMAP),
    ))
}

async fn sitemap_part(
    State(mediator): State<Arc<Mediator>>,
    Path(file): Path<String>,
    parts: Parts,
    search_engines_welcome: bool,
) -> Response {
    // Named by a number from one, written without a nought before it, so that each part has one
    // address; any other name is a page that is not there.
    let Some(part) = file.strip_suffix(".xml").and_then(part_numbered) else {
        return not_there();
    };
    if !is_welcomed(&parts, search_engines_welcome) {
        return not_there();
    }
    let pages = match pages_asked(&mediator, &parts).await {
        Ok(pages) => pages,
        Err(answer) => return *answer,
    };
    // A part there is none of is a page that is not there, as is every part of a website whose
    // pages fit in the one sitemap, which is then no index.
    let first = (part - 1).saturating_mul(MOST_ADDRESSES_IN_A_SITEMAP);
    if pages.len() <= MOST_ADDRESSES_IN_A_SITEMAP || first >= pages.len() {
        return not_there();
    }
    let these = &pages[first..pages.len().min(first + MOST_ADDRESSES_IN_A_SITEMAP)];
    send(urlset(&served_as_of(&parts.extensions).address(), these))
}

// The part `number` names, where it is a number from one up.
fn part_numbered(number: &str) -> Option<usize> {
    if number.is_empty()
        || number.starts_with('0')
        || !number.bytes().all(|digit| digit.is_ascii_digit())
    {
        return None;
    }
    // A number too large to be counted names a part far past any there is.
    number.parse().ok()
}

// The websites a reader is sent to, which are the two that are neither a try website nor
// development, and only where the setting welcomes search engines at all: a try website says on
// every page that whatever is entered there may be removed at any time, so a result indexed from
// one would put somebody's practice in front of the world. Decided by the address the request was
// reached at, as site.rs placed it.
fn is_welcomed(parts: &Parts, search_engines_welcome: bool) -> bool {
    let served_as = served_as_of(&parts.extensions);
    search_engines_welcome && !served_as.is_try() && served_as == served_as.counts_as()
}

async fn pages_asked(mediator: &Mediator, parts: &Parts) -> Result<Vec<String>, Box<Response>> {
    let website: Website = website_of(&parts.extensions);
    let addresses = mediator
        .query(AddressesOfWebsite {
            website: website.host().to_owned(),
        })
        .await
        // There is no page of the site's own for a failure yet: that comes with the errors, which
        // will answer this in its place.
        .map_err(|_| Box::new(StatusCode::INTERNAL_SERVER_ERROR.into_response()))?;
    Ok(pages_of(&addresses))
}

// The site's own page for what is not there comes with the errors; until then it is the status
// alone, which is what that page will be answered with.
fn not_there() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

fn send(body: String) -> Response {
    (
        [
            // What it says depends on the host it was asked at, so a cache that serves more than
            // one host must not give one's answer for another's.
            (VARY, HeaderValue::from_static("Host")),
            // Asked again each time, as the robots file is, and for the same reason: a website
            // just told search engines are welcome should not be kept out by a copy of this.
            (CACHE_CONTROL, HeaderValue::from_static("public, no-cache")),
            (
                CONTENT_TYPE,
                HeaderValue::from_static("application/xml; charset=utf-8"),
            ),
        ],
        body,
    )
        .into_response()
}

fn urlset(origin: &str, paths: &[String]) -> String {
    let mut written = format!("{XML}<urlset xmlns=\"{NAMESPACE}\">\n");
    for path in paths {
        let location = escape(&format!("{origin}{}", encode_uri(path)));
        let _ = writeln!(written, "  <url><loc>{location}</loc></url>");
    }
    written.push_str("</urlset>\n");
    written
}

fn index(origin: &str, parts: usize) -> String {
    let mut written = format!("{XML}<sitemapindex xmlns=\"{NAMESPACE}\">\n");
    for part in 1..=parts {
        let location = escape(&format!("{origin}/sitemap-{part}.xml"));
        let _ = writeln!(written, "  <sitemap><loc>{location}</loc></sitemap>");
    }
    written.push_str("</sitemapindex>\n");
    written
}

// `path` as JavaScript's encodeURI writes it, which is what the TypeScript site lists: every byte
// of what is not a letter, a digit or one of the marks an address may have written as a percent
// and its two hexadecimal digits, so that an address with a letter outside ASCII in it is listed
// as a search engine reads one.
fn encode_uri(path: &str) -> String {
    const LEFT_AS_THEY_ARE: &[u8] = b"-_.!~*'();/?:@&=+$,#";
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || LEFT_AS_THEY_ARE.contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
