//! Which website a request is for, and so what the site it is served by is called, both read
//! from the host the request was addressed to (site.feature). One server answers for every
//! website (`Website.feature`), so neither is set once for the server: a page asks for them
//! where it needs them.
//!
//! What the site is called is the site's own name rather than a word of anybody's language: it
//! is in no catalogue, and the site's pages and its emails (`email_writer.rs`) both call it this.
//! A catalogue that spelled it out would be a second place the site is called something, and
//! the two would come to disagree.
//!
//! The TypeScript site places a request with a decoration of Fastify's request and a hook as it
//! arrives; here it is a layer over the router, which keeps the website in the request's
//! extensions, where a page reads it through the functions below. A layer rather than an
//! extractor each page calls, since the refusal of a request for no website has to come before
//! anything else is done for it: a layer runs before the layers laid beneath it and before any
//! page's extractors, and answers in the page's place, where an extractor would leave the
//! refusing to every page and to the fallback, and the one that forgot would serve a page as no
//! website at all.
//!
//! Fastify reads the host for `site.ts`, the forwarded one included where a proxy is trusted.
//! axum reads no host of its own, so that is done here, from the proxies `trusted_proxy.rs`
//! believes and from nothing else.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, HOST};
use axum::http::{Extensions, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};

use crate::trusted_proxy::Believed;

/// Where the health check is (`maintenance.ts` says why it is let through).
const HEALTH_CHECK: &str = "/api/site/health";

/// What the site `website` serves is called.
#[must_use]
pub fn site_name_for(website: Website) -> &'static str {
    match website.site() {
        Site::CroquetScores => "Croquet Scores",
        Site::GateballScores => "Gateball Scores",
    }
}

/// What a request's extensions, and its answer's, keep of where it was placed: the website it
/// was addressed to. Which website it is for is worked out from that when it is asked, so the
/// two cannot come to disagree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// Which website the request was addressed to. Read it through [`served_as_of`].
    pub served_as: Website,
}

fn placed(extensions: &Extensions) -> Placed {
    // A page asking of a request that was never placed has been put on a router without the
    // placing laid over it: a mistake in putting the site together, and not something a reader
    // sent, so it is not shown as one website or another.
    *extensions
        .get::<Placed>()
        .expect("The request has not been placed on a website.")
}

/// Which website the request with `extensions` was addressed to, by the address it came by. It
/// is [`website_of`] for every website but development, which is addressed as itself and is for
/// croquetscores.com. Asked for what a reader is shown or sent of the address they came by,
/// such as the link in an email; what is kept and read is [`website_of`]'s.
///
/// # Panics
///
/// Where the request was never placed on a website: see [`place_requests`].
#[must_use]
pub fn served_as_of(extensions: &Extensions) -> Website {
    placed(extensions).served_as
}

/// Which website the request with `extensions` is for, as far as what is kept and read:
/// development is for croquetscores.com. Every request that reaches a page has one, because
/// [`place_requests`] answers the rest before they get there.
///
/// # Panics
///
/// Where the request was never placed on a website: see [`place_requests`].
#[must_use]
pub fn website_of(extensions: &Extensions) -> Website {
    served_as_of(extensions).counts_as()
}

/// What the site serving the request with `extensions` is called.
///
/// # Panics
///
/// Where the request was never placed on a website: see [`place_requests`].
#[must_use]
pub fn site_name_of(extensions: &Extensions) -> &'static str {
    site_name_for(website_of(extensions))
}

// Not a page of any website, and so not drawn with a website's shell, its name or its words:
// there is none to speak for it, which is the whole of what is wrong with the request.
const MISDIRECTED_PAGE: &str = r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Misdirected request</title>
  </head>
  <body>
    <h1>Misdirected request</h1>
    <p>This server does not answer for the address you asked for.</p>
  </body>
</html>
"#;

/// The router given, with every request it answers placed on the website its host names, and
/// one that names none answered 421 Misdirected Request before anything else is done for it
/// (`unknownHost.feature`). A host forwarded to the site is read only from one of
/// `trusted_proxies`.
///
/// A layer runs before the layers laid beneath it, so this is laid over every part that reads
/// the website, the ones that refuse a request among them, and under the security headers,
/// which every answer carries, this one included. Like those, it covers only the routes and the
/// fallback already on the router when it is laid.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn place_requests<S>(router: Router<S>, trusted_proxies: &[String]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let believed = Arc::new(Believed::of(trusted_proxies));
    router.layer(from_fn(move |request: Request, next: Next| {
        let believed = Arc::clone(&believed);
        async move { placing(believed.as_ref().as_ref(), request, next).await }
    }))
}

async fn placing(believed: Option<&Believed>, mut request: Request, next: Next) -> Response {
    // A host that is not text is no website's, as one that is not there is not.
    let host = host_of(&request, believed).unwrap_or_default();
    if let Ok(served_as) = Website::addressed_to(&host) {
        let placed = Placed { served_as };
        request.extensions_mut().insert(placed);
        let mut response = next.run(request).await;
        // Kept on the answer as well, since whatever is laid outside this layer, such as what
        // answers a failure with a page, sees the answer and not the request this layer handed
        // on. Fastify's error handler is handed the request, which is why the TypeScript site
        // needs no such thing. The refusal below and the health check let through for no
        // website carry none, as the TypeScript site's requests are undecorated: what reads it
        // from an answer asks first whether there is one, rather than through the functions
        // above.
        response.extensions_mut().insert(placed);
        return response;
    }
    // Answered whoever asks and placed on nothing: it reads no website, and a probe that calls
    // the instance by its address is not misdirected.
    if request.uri().path() == HEALTH_CHECK {
        return next.run(request).await;
    }
    misdirected(request.uri().path().starts_with("/api/"))
}

/// The host `request` was addressed to: the one forwarded to the site, where it came from a
/// proxy the site believes and one was, and otherwise its own. Its own is in its Host header,
/// or, for a request sent over HTTP/2, which has none, in its address. The refusal of changes
/// asked for by another site reads it too (`cross_site.rs`), so that an origin is judged against
/// the host the request was placed by and not against one read another way.
pub(crate) fn host_of(request: &Request, believed: Option<&Believed>) -> Option<String> {
    // The address of the connection is put on every request by the server that listens for
    // the site. A request without it is from nothing the site can tell is a proxy, so what it
    // says it was forwarded for is not believed: behind a proxy, that is every request refused,
    // which is noticed the first time a page is asked for.
    let from_believed = believed.is_some_and(|believed| {
        request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .is_some_and(|ConnectInfo(connection)| believed.believes(connection.ip()))
    });
    if from_believed {
        // Each proxy on the way adds the host it was sent, after what was there, so the last
        // is the one the proxy nearest the site wrote. Read as Fastify reads it, across every
        // header of the name, as Node joins them.
        //
        // A header that is not text makes the whole of it so, rather than being passed over:
        // what was left would end in what came before it, which the proxy did not write.
        let forwarded = request
            .headers()
            .get_all("x-forwarded-host")
            .iter()
            .map(|written| written.to_str().ok())
            .collect::<Option<Vec<_>>>()?
            .join(",");
        if !forwarded.is_empty() {
            let last = forwarded.rsplit(',').next().unwrap_or_default();
            return Some(last.trim().to_owned());
        }
    }
    // An empty Host header is no host, and the address is read in its place, as Fastify reads
    // one: a request whose own is neither is placed on nothing.
    request
        .headers()
        .get(HOST)
        .and_then(|host| host.to_str().ok())
        .filter(|host| !host.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            request
                .uri()
                .authority()
                .map(|authority| authority.as_str().to_owned())
        })
}

// The answer is to whoever asked, about the address they asked by, so it is not for a cache to
// hand to the next.
fn misdirected(api: bool) -> Response {
    let (content_type, body) = if api {
        (
            "application/json; charset=utf-8",
            r#"{"error":"Request.Misdirected"}"#,
        )
    } else {
        ("text/html; charset=utf-8", MISDIRECTED_PAGE)
    };
    (
        StatusCode::MISDIRECTED_REQUEST,
        [
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
            (CONTENT_TYPE, HeaderValue::from_static(content_type)),
        ],
        body,
    )
        .into_response()
}
