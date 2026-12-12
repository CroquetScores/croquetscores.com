//! Whether search engines are asked to index the site, which is a setting and not a page's own
//! business: a site being tried by a few people first should not be found by anybody who has not
//! been sent there, and a result once indexed is slow to be forgotten (searchEngines.feature).
//!
//! Said twice, because each covers what the other does not. The robots file is what a crawler
//! reads before it reads anything else. The header is on every answer, so a page linked to from
//! somewhere before the crawler read the file, and a file that is no page, say the same.
//!
//! `searchEngines.ts` does both from one Fastify hook and one route. Here they are two parts, laid
//! in two places by the composition root (server.rs): the robots file is a route beneath the
//! placing of requests, since it reads the website the request was placed on, and the header is a
//! layer over everything that answers, the errors included, so that a page that is not there and
//! a failure say it as much as a page does.

use std::fmt::Write as _;

use axum::Router;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::middleware::map_response;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::site::{Placed, served_as_of};

const X_ROBOTS_TAG: HeaderName = HeaderName::from_static("x-robots-tag");

const KEEP_AWAY: &str = "User-agent: *\nDisallow: /\n";

// What is not for readers, and so not for a search engine to list even where the rest is welcome.
// The admin and sign-in have nothing to be found in, and the API is for the admin and the apps.
const WELCOME: &str = "User-agent: *\nDisallow: /admin\nDisallow: /api/\nDisallow: /auth/\n";

/// Whether search engines are welcome on `served_as`, the website a request was addressed to,
/// where the setting is `search_engines_welcome`: only on the websites a reader is sent to, which
/// are the two that are neither a try website nor development. The setting is the server's, and
/// one server answers for them all; a try website says on every page that whatever is entered
/// there may be removed at any time, so a result indexed from one would put somebody's practice in
/// front of the world. So the setting is not enough. A request placed on no website, which is
/// `None`, is kept away rather than guessed at.
#[must_use]
pub fn is_welcomed(served_as: Option<Website>, search_engines_welcome: bool) -> bool {
    search_engines_welcome
        && served_as.is_some_and(|website| !website.is_try() && website == website.counts_as())
}

/// Says that what an answer with `headers` says depends on the host it was asked at, so that a
/// cache serving more than one host does not give one's answer for another's. Added to what it
/// already varies by, in the one header, as `varyByHost` adds it, and not again where it already
/// varies by the host or by everything.
pub fn vary_by_host(headers: &mut HeaderMap) {
    let already: Vec<&[u8]> = headers
        .get_all(VARY)
        .iter()
        .map(HeaderValue::as_bytes)
        // An empty one names nothing, and joined in would leave an empty member in the list.
        .filter(|value| !value.trim_ascii().is_empty())
        .collect();
    let names_the_host = already.iter().any(|value| {
        value.split(|byte| *byte == b',').any(|each| {
            let each = each.trim_ascii();
            each.eq_ignore_ascii_case(b"host") || each == b"*"
        })
    });
    if names_the_host {
        return;
    }
    let mut varied = already.join(&b", "[..]);
    if !varied.is_empty() {
        varied.extend_from_slice(b", ");
    }
    varied.extend_from_slice(b"Host");
    // Made of header values already sent and plain letters, so it is one too.
    if let Ok(varied) = HeaderValue::from_bytes(&varied) {
        headers.insert(VARY, varied);
    }
}

/// The router given, with the robots file at `/robots.txt`. It reads the website from where the
/// request was placed, so [`crate::site::place_requests`] is laid over it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_robots_file<S>(router: Router<S>, search_engines_welcome: bool) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        "/robots.txt",
        get(move |parts: Parts| async move { robots_file(&parts, search_engines_welcome) }),
    )
}

fn robots_file(parts: &Parts, search_engines_welcome: bool) -> Response {
    let served_as = served_as_of(&parts.extensions);
    let found = is_welcomed(Some(served_as), search_engines_welcome);
    let mut written = (if found { WELCOME } else { KEEP_AWAY }).to_owned();
    // A website that is found says where its pages are listed. The address is the website's own
    // and never the request's host, which is whatever its sender wrote.
    if found {
        let _ = writeln!(written, "Sitemap: {}/sitemap.xml", served_as.address());
    }
    let mut response = (
        [
            // Asked again each time, since the file is small and a site that has just been told
            // it is welcome should not be kept out by a copy of this one.
            (CACHE_CONTROL, HeaderValue::from_static("public, no-cache")),
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            ),
        ],
        written,
    )
        .into_response();
    vary_by_host(response.headers_mut());
    response
}

/// The router given, with every answer it gives varying by the host, and asking not to be indexed
/// where search engines are not welcome on the website the request was placed on. It reads that
/// from the answer, where the placing leaves it (site.rs), so it is laid over the placing and
/// over the errors, which draw a failure's page from the answer the placing left. A route, a
/// fallback or a router merged or nested after this is not covered, so it is called on the
/// finished router.
pub fn ask_search_engines<S>(router: Router<S>, search_engines_welcome: bool) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(map_response(move |mut response: Response| async move {
        let served_as = response
            .extensions()
            .get::<Placed>()
            .map(|placed| placed.served_as);
        let headers = response.headers_mut();
        vary_by_host(headers);
        if !is_welcomed(served_as, search_engines_welcome) {
            headers.insert(X_ROBOTS_TAG, HeaderValue::from_static("noindex, nofollow"));
        }
        response
    }))
}
