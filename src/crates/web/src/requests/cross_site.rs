//! Refusing changes asked for by another site (`cross_site.feature`).
//!
//! A page on another site can make a reader's browser post a form here, and the browser sends
//! along everything it holds for this site when it does. So a request that would change
//! something is refused when it came from somewhere else.
//!
//! A read of the site's own API, under /api/site, is judged as a change is, since that API is for
//! this site's pages and nobody else's. No CORS headers are sent, so another site's script cannot
//! read what it answers, but the reader's session is still sent with the request (`SameSite=Lax`
//! sends it on a top-level GET too). Refusing the request before it reaches a route keeps another
//! site from spending a reader's session on these reads at all, and so from timing them and the
//! other leaks CORS does not cover; it still holds if a read there ever comes to change
//! something or CORS is ever opened by mistake; and it keeps another site's page from calling
//! through a visitor's browser the reads that need no session. Reads anywhere else are left
//! alone, since a link to a page here from another site has to keep working.
//!
//! That includes the public API's reads under /api/v1, some of which the admin asks with the
//! reader's session and are answered only to them: a tournament's notes, scorers and teams, and
//! the tournaments a reader looks after. The API is for other sites' apps as much as this one's
//! pages, so it is not refused by where a request came from. Another site can still have a
//! reader's browser ask one of these, and spend nothing but a read the reader alone is shown,
//! since no CORS headers are sent; a change there is refused as any change is. That is carried
//! knowingly, as the next paragraph's risk is.
//!
//! No token is needed to tell. Browsers say where a request came from in Sec-Fetch-Site, and
//! one too old to say so there still says so in Origin. A request carrying neither is let
//! through: a mobile app, a script or another server has no cookies of a reader's to be spent,
//! and that is the whole of what this is here to stop.
//!
//! That last step is a judgement rather than a proof. A browser old enough to send neither
//! header exists (Firefox before 70 sent no Origin on a form post, and Sec-Fetch-Site only
//! arrived in Firefox 90), and a proxy or an extension can strip Origin from a current one. A
//! forgery from one of those is not caught. Held against a token on every form, on a site whose
//! readers are on browsers of this decade, that is a risk worth carrying; it is written down
//! here so it is carried knowingly.
//!
//! The judging is [`is_refused`], and [`refuse_cross_site`] lays it over the site,
//! reading each request's headers into a [`Provenance`] and answering a refused one.

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::IntoResponse;
use croquetscores_domain::tournaments::value_objects::website::Website;
use url::Url;

use crate::requests::trusted_proxy::Believed;
use crate::serving::errors::{Failed, WithStatus};
use crate::serving::site;

/// What a refusal is named by, for a program to tell it from any other.
pub const CROSS_SITE: &str = "Request.CrossSite";

/// What a request says of where it came from, and where it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    /// What the request asks to be done: `GET`, `POST` and the rest, however it is capitalised.
    pub method: String,
    /// The path of the address asked for, without its query: whether it is under the site's own
    /// API decides whether a read is judged at all.
    pub path: String,
    /// What the browser said in Sec-Fetch-Site, where it said anything.
    pub sec_fetch_site: Option<String>,
    /// What the browser said in Origin, where it said anything.
    pub origin: Option<String>,
    /// What the request was addressed to: the website it is for, which an origin has to be one
    /// of this site's to be let through.
    pub host: Option<String>,
}

/// Methods that change something. Anything else only reads, and reading cannot be forged into
/// doing anything.
const CHANGING: [&str; 4] = ["POST", "PUT", "PATCH", "DELETE"];

/// Where the site's own API is, every request to which is judged, a read as well as a change.
const SITE_API: &str = "/api/site";

/// Whether `path` is the site's own API: /api/site or anything under it, and not an address that
/// only begins with the same letters, as /api/sitemap does.
fn is_the_sites_own_api(path: &str) -> bool {
    path.strip_prefix(SITE_API)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// "same-origin" is this site. "none" is the reader acting directly: the address bar, a
/// bookmark. "same-site" is refused along with "cross-site": a subdomain is still somebody
/// else's page until something here says otherwise.
const TRUSTED: [&str; 2] = ["same-origin", "none"];

/// The host an origin names, with its port where the port is not the one its scheme goes to
/// anyway, or nothing where the origin cannot be read as an address. An origin read as an
/// address that names no host, as `file://` is, names the empty one.
fn host_of(origin: &str) -> Option<String> {
    let address = Url::parse(origin).ok()?;
    let host = address.host_str().unwrap_or_default();
    Some(match address.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

/// Whether `request` is refused: it would change something or asks for the site's own API, and
/// it came from somewhere other than the website it was addressed to.
#[must_use]
pub fn is_refused(request: &Provenance) -> bool {
    if !CHANGING.contains(&request.method.to_uppercase().as_str())
        && !is_the_sites_own_api(&request.path)
    {
        return false;
    }

    if let Some(sec_fetch_site) = &request.sec_fetch_site {
        return !TRUSTED.contains(&sec_fetch_site.as_str());
    }

    let Some(origin) = &request.origin else {
        return false;
    };

    // A browser sends "null" from a sandboxed frame, a data: URL and the like: places that
    // are, by design, not this site.
    if origin == "null" {
        return true;
    }

    // The site answers for several websites, so there is no one host to judge an origin
    // against but the one this request was addressed to. Nothing to compare against, and an
    // origin saying the request came from somewhere, is refused: the answer that cannot be
    // wrong in the dangerous direction.
    let Some(expected) = request.host.as_deref().filter(|host| !host.is_empty()) else {
        return true;
    };

    // An origin that cannot be read is refused for the same reason.
    host_of(origin).is_none_or(|from| Website::spelled(&from) != Website::spelled(expected))
}

/// The router given, with every request it answers that [`is_refused`] refuses answered 403 with
/// [`CROSS_SITE`] before it reaches a route. The host it is judged against is the one the
/// request was placed by (site.rs), read from one of `trusted_proxies` where it was forwarded.
///
/// Laid as close to the routes as it can be, after every other part that reads the request and
/// before any route: so that nothing that changes something can be reached from another site by
/// forgetting to ask, and so that a refusal is answered as any failure is, a page with the
/// site's shell or the API's shape, which needs the request placed, spoken to and read for its
/// reader first. Like every layer, it covers only the routes and the fallback already on the
/// router when it is laid.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn refuse_cross_site<S>(router: Router<S>, trusted_proxies: &[String]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let believed = Arc::new(Believed::of(trusted_proxies));
    router.layer(from_fn(move |request: Request, next: Next| {
        let believed = Arc::clone(&believed);
        async move {
            let provenance = Provenance {
                method: request.method().as_str().to_owned(),
                path: request.uri().path().to_owned(),
                sec_fetch_site: header(request.headers(), "sec-fetch-site"),
                origin: header(request.headers(), "origin"),
                host: site::host_of(&request, believed.as_ref().as_ref()),
            };
            if is_refused(&provenance) {
                return Failed(Box::new(
                    WithStatus::new(
                        StatusCode::FORBIDDEN,
                        "That can only be done from this site.",
                    )
                    .coded(CROSS_SITE),
                ))
                .into_response();
            }
            next.run(request).await
        }
    }))
}

// Every header of the name, joined with commas, so that a request saying two things in one is
// judged as saying neither alone: "same-origin, cross-site" is not trusted, and two origins are
// no address. Taking the first would let through a change that ought to be refused. A value that
// is not text is read as near to it as can be, rather than as no header: it is still a browser
// saying something, and what it says is not this site, where taken for no header a change
// carrying it would be let through.
fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    let written: Vec<String> = headers
        .get_all(name)
        .iter()
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
        .collect();
    (!written.is_empty()).then(|| written.join(", "))
}
