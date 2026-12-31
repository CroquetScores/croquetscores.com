//! Telling the reader's browser how to treat what it is sent (`security_headers.feature`).
//!
//! A browser does what it is allowed to do with a page unless the page says otherwise, so the
//! site says otherwise, in one place and to every answer: an error and a file as much as a
//! page, so that a route added later cannot be the one that forgot. That is why this is a layer
//! over the whole router, the fallback included, rather than something each route calls.
//!
//! The policy for what a page may load is as narrow as the pages allow. It refuses loading
//! anything from anywhere but the few places the site uses: Google's reCAPTCHA, to tell people
//! from programs, Cloudflare's web analytics, to count the pages read, and `PayPal` and Google's
//! sign-in, which a form is sent on to. Chrome holds a redirect after a form to form-action too,
//! which is why the sign-in is named there.
//!
//! The pages are written with scripts of their own, in the page, and a script written into a page
//! runs only where it is one of those: the policy names each by the SHA-256 of its text, rather
//! than letting every script in a page run, so that one slipped into a page by something a reader
//! wrote is not run. Each is a constant beside the page that writes it, the same on every page,
//! and whatever differs from page to page is given on its element, which the hash does not cover.
//! A script added to a page and not to [`PAGE_SCRIPTS`] is not run, which the page's own
//! scenarios see. 'unsafe-inline' is named beside the hashes for the browsers that know the first
//! version of the policy and not hashes, older tablets among them, which would otherwise run no
//! script of the site's at all: a browser that knows hashes passes over 'unsafe-inline' where a
//! hash is named, so for it the hashes are the whole of what runs. A hash rather than a nonce,
//! since a nonce has to reach every page from the request, and a page is written in many places
//! that do not have it. Styles come only from the site's own stylesheets: a page has no style
//! written into it, so a style slipped into one, which can lay a false form over the page or read
//! what a field holds by the addresses it asks for, is refused.
//!
//! Google is named only beneath `/recaptcha/`, and not as a whole address: reCAPTCHA's script, the
//! frame it shows and what it asks for are all found there, and a great deal else Google serves
//! from those addresses can be made to answer with a script chosen by whoever asks, which a policy
//! naming the whole address would run. A browser leaves a source's path out once a request has
//! been redirected, so this narrows what a page asks for, and not every redirect Google makes.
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

use std::fmt::Write as _;
use std::sync::LazyLock;

use axum::Router;
use axum::http::header::{
    CONTENT_SECURITY_POLICY, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY, X_CONTENT_TYPE_OPTIONS,
    X_FRAME_OPTIONS,
};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::map_response;
use axum::response::Response;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

use crate::discovery::web_app_manifest;
use crate::page::{account_menu, layout, sent_once_script, text_size_script};
use crate::public::accounts::{api_keys, recaptcha, register};
use crate::public::lists::{tournament_lists, year};
use crate::public::site_pages::help_search_panel;
use crate::public::tournaments::{commentary, competition_pages, print_pieces};

/// Every script the site writes into a page, as the constant it is written from. A constant that
/// holds its element as well, opening and closing tags, is named by the text between them.
const PAGE_SCRIPTS: [&str; 18] = [
    account_menu::CLOSING_SCRIPT,
    layout::MENU_SCRIPT,
    layout::SEARCH_SCRIPT,
    text_size_script::TEXT_SIZE_SCRIPT,
    sent_once_script::SENT_ONCE_SCRIPT,
    web_app_manifest::INSTALL_SCRIPT,
    help_search_panel::SCRIPT,
    print_pieces::PRINT_PIECES_SCRIPT,
    tournament_lists::ROWS_SCRIPT,
    tournament_lists::TO_FOLLOWS_FROM,
    tournament_lists::REGIONS_SCRIPT,
    competition_pages::PRINT_BUTTON_SCRIPT,
    recaptcha::RECAPTCHA_SCRIPT,
    register::GOOGLE_TERMS_SCRIPT,
    year::MONTHS_SCRIPT,
    commentary::COMMENT_SCRIPT,
    api_keys::LIST_SCRIPT,
    api_keys::DIALOG_SCRIPT,
];

/// What a browser runs of `script`: the text between its tags where it holds them, and all of it
/// where it does not.
fn text_of(script: &str) -> &str {
    let opened = script
        .find("<script")
        .and_then(|at| script[at..].find('>').map(|end| at + end + 1))
        .unwrap_or(0);
    let closed = script.rfind("</script>").unwrap_or(script.len());
    &script[opened..closed]
}

/// The policy, worked out once, since the scripts it names are the site's own and do not change
/// while it runs.
static POLICY: LazyLock<String> = LazyLock::new(|| {
    let mut scripts = String::new();
    for script in PAGE_SCRIPTS {
        let _ = write!(
            scripts,
            " 'sha256-{}'",
            STANDARD.encode(Sha256::digest(text_of(script).as_bytes()))
        );
    }
    format!(
        concat!(
            "default-src 'self'; ",
            "script-src 'self' 'unsafe-inline'{} https://www.google.com/recaptcha/ https://www.gstatic.com/recaptcha/ https://static.cloudflareinsights.com; ",
            "style-src 'self'; ",
            "img-src 'self' data:; ",
            "connect-src 'self' https://www.google.com/recaptcha/ https://cloudflareinsights.com; ",
            "frame-src 'self' https://www.google.com/recaptcha/; ",
            "form-action 'self' https://www.paypal.com https://accounts.google.com; ",
            "frame-ancestors 'none'; ",
            "base-uri 'self'; ",
            "object-src 'none'",
        ),
        scripts
    )
});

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
        .or_insert(HeaderValue::from_static(&POLICY));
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
