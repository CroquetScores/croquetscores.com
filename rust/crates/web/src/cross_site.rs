//! Refusing changes asked for by another site (cross_site.feature).
//!
//! A page on another site can make a reader's browser post a form here, and the browser sends
//! along everything it holds for this site when it does. So a request that would change
//! something is refused when it came from somewhere else.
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
//! Only the judging is here. Reading a request's headers into a `Provenance` and answering a
//! refused one, as `crossSite.ts` does for the TypeScript site, wait for the site itself to be
//! put together, since they are written for whatever serves it.

use croquetscores_domain::tournaments::value_objects::website::Website;
use url::Url;

/// What a request says of where it came from, and where it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    /// What the request asks to be done: `GET`, `POST` and the rest, however it is capitalised.
    pub method: String,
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

/// "same-origin" is this site. "none" is the reader acting directly: the address bar, a
/// bookmark. "same-site" is refused along with "cross-site": a subdomain is still somebody
/// else's page until something here says otherwise.
const TRUSTED: [&str; 2] = ["same-origin", "none"];

/// The host an origin names, with its port where the port is not the one its scheme goes to
/// anyway, or nothing where the origin cannot be read as an address. An origin read as an
/// address that names no host, as `file://` is, names the empty one, as it does on the
/// TypeScript site.
fn host_of(origin: &str) -> Option<String> {
    let address = Url::parse(origin).ok()?;
    let host = address.host_str().unwrap_or_default();
    Some(match address.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}

/// Whether `request` is refused: it would change something, and it came from somewhere other
/// than the website it was addressed to.
#[must_use]
pub fn is_refused(request: &Provenance) -> bool {
    if !CHANGING.contains(&request.method.to_uppercase().as_str()) {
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
