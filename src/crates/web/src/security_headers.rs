//! Telling the reader's browser how to treat what it is sent (`security_headers.feature`).
//!
//! A browser does what it is allowed to do with a page unless the page says otherwise, so the
//! site says otherwise, in one place and to every answer: an error and a file as much as a
//! page, so that a route added later cannot be the one that forgot. That is why this is a layer
//! over the whole router, the fallback included, rather than something each route calls.
//!
//! The policy for what a page may load is as narrow as the pages allow. It keeps
//! 'unsafe-inline' for scripts and styles because the pages are written with their own inline
//! ones (the search box, the registration form, style attributes); refusing those means moving
//! them out or giving each a nonce, and that is a change to every page rather than to this.
//! What it does refuse is loading anything from anywhere but the few places the site uses:
//! Google's reCAPTCHA, to tell people from programs, Cloudflare's web analytics, to count the
//! pages read, and `PayPal` and Google's sign-in, which a form is sent on to. Chrome holds a
//! redirect after a form to form-action too, which is why the sign-in is named there.
//!
//! It is therefore not a defence against a script slipped into a page, and is not to be leaned
//! on as one: inline scripts run, and so does anything Google serves from its address as a
//! whole.
//!
//! Another site a link is followed to is told the site's address and not the page's, the
//! camera, microphone and location are refused to every page, since the site uses none of them,
//! and a window of another site's is given no reach into one of the site's.
//!
//! An answer that already carries one of these keeps it, so that a page that needs a stricter
//! policy, or to be framed, can say so.
//!
//! Strict-Transport-Security does not name the sites beneath this one. They are not all this
//! site's to commit to a year of secure connections, and a browser holds the promise for the
//! whole year.
//!
//! The site is put together by handing its router to each of the web tier's parts in turn, so
//! that the parts still to come (the assets, the errors, the limit on pages, maintenance) are
//! applied the same way. A layer covers only the routes and the fallback already on the router
//! when it is laid, so this one is laid last, over the router once everything else is on it.

use axum::Router;
use axum::http::header::{
    CONTENT_SECURITY_POLICY, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY, X_CONTENT_TYPE_OPTIONS,
    X_FRAME_OPTIONS,
};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::map_response;
use axum::response::Response;

const POLICY: &str = concat!(
    "default-src 'self'; ",
    "script-src 'self' 'unsafe-inline' https://www.google.com https://www.gstatic.com https://static.cloudflareinsights.com; ",
    "style-src 'self' 'unsafe-inline'; ",
    "img-src 'self' data:; ",
    "connect-src 'self' https://www.google.com https://cloudflareinsights.com; ",
    "frame-src 'self' https://www.google.com; ",
    "form-action 'self' https://www.paypal.com https://accounts.google.com; ",
    "frame-ancestors 'none'; ",
    "base-uri 'self'; ",
    "object-src 'none'",
);

// Neither is among the names the http crate gives.
const PERMISSIONS_POLICY: HeaderName = HeaderName::from_static("permissions-policy");
const CROSS_ORIGIN_OPENER_POLICY: HeaderName =
    HeaderName::from_static("cross-origin-opener-policy");

/// The router given, with the headers sent on every answer it gives that does not already
/// carry them. A route, a fallback or a router merged or nested after this is not covered, so
/// it is called on the finished router.
pub fn register_security_headers<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    // A layer and not a route layer, since a route layer leaves out the fallback, and the
    // answer to a page that is not there is one of every answer.
    router.layer(map_response(with_security_headers))
}

async fn with_security_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    // A year, in seconds.
    headers
        .entry(STRICT_TRANSPORT_SECURITY)
        .or_insert(HeaderValue::from_static("max-age=31536000"));
    headers
        .entry(X_CONTENT_TYPE_OPTIONS)
        .or_insert(HeaderValue::from_static("nosniff"));
    // For browsers that read this and not frame-ancestors; both say the same.
    headers
        .entry(X_FRAME_OPTIONS)
        .or_insert(HeaderValue::from_static("DENY"));
    headers
        .entry(CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static(POLICY));
    // The whole address of a page can name a tournament, a search or a token, so another site a
    // link goes to is told the site's address and no more, and nothing over a connection that is
    // not secure.
    headers
        .entry(REFERRER_POLICY)
        .or_insert(HeaderValue::from_static("strict-origin-when-cross-origin"));
    // The site asks for none of these, so a page that does is not one of the site's own.
    headers
        .entry(PERMISSIONS_POLICY)
        .or_insert(HeaderValue::from_static(
            "camera=(), microphone=(), geolocation=()",
        ));
    // The site opens no window of its own and Google's sign-in is a redirect, so a window from
    // another site is given no reach into one of the site's.
    headers
        .entry(CROSS_ORIGIN_OPENER_POLICY)
        .or_insert(HeaderValue::from_static("same-origin"));
    response
}
