//! What lets a reader put the site on their phone's home screen, as `webAppManifest.ts` is for the
//! TypeScript site (webAppManifest.feature): the manifest a browser reads, the links to it and to
//! the website's pictures that go into every page's head, and the offer in the footer, the link to
//! the help that says how and the button that installs the site, which every page drawn in the
//! shell has (layout.rs).
//!
//! The manifest is the website's, named for it and drawn with its pictures, and is the same in
//! every language and for every reader. A try website is somewhere to try the site, not an app to
//! keep, so it has no manifest and its pages link to none.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};
use serde_json::json;

use crate::assets::Assets;
use crate::errors::not_there;
use crate::escape::escape;
use crate::language::Speaking;
use crate::search_engines::vary_by_host;
use crate::site::{Placed, site_name_for, website_of};

/// Where the manifest is asked for.
pub const MANIFEST_PATH: &str = "/manifest.webmanifest";

// The colours of the site, as site.css has them: the bars' green, the bars' black in the dark,
// and the page's own pale green, which a phone shows while the site opens.
const BARS_IN_LIGHT: &str = "#398639";
const BARS_IN_DARK: &str = "#20201f";
const PAGE_IN_LIGHT: &str = "#e6f2e6";

// A day, in seconds: the manifest changes only with a deploy, and a browser checks it seldom.
const A_DAY: u64 = 60 * 60 * 24;

// Where the end of a page's head is, which the links go before.
const HEAD_END: &str = "</head>";

// The folder of each site's pictures among the site's files.
fn icon_folder(site: Site) -> &'static str {
    match site {
        Site::CroquetScores => "croquet-scores",
        Site::GateballScores => "gateball-scores",
    }
}

fn picture_of(assets: &Assets, site: Site, file: &str) -> String {
    assets.url(&format!("app-icons/{}/{file}", icon_folder(site)))
}

/// The manifest of `website`, which is called `name`, written in the order `webAppManifest.ts`
/// writes it. The app is the whole website, opened at its home page and known by it, so that the
/// address it is opened at can change without a phone taking it for another app, and with no
/// controls of the browser's own.
///
/// # Panics
///
/// Where an icon it names is not among the site's files, as `Assets::url` does.
#[must_use]
pub fn manifest_of(assets: &Assets, website: Website, name: &str) -> String {
    let site = website.site();
    let icon = |file: &str, sizes: &str| {
        format!(
            r#"{{"src":{},"sizes":{},"type":"image/png"}}"#,
            json!(picture_of(assets, site, file)),
            json!(sizes)
        )
    };
    format!(
        r#"{{"id":"/","name":{name},"short_name":{name},"start_url":"/","scope":"/","display":"standalone","theme_color":{},"background_color":{},"icons":[{},{}]}}"#,
        json!(BARS_IN_LIGHT),
        json!(PAGE_IN_LIGHT),
        icon("android-icon-192x192.png", "192x192"),
        icon("android-icon-512x512.png", "512x512"),
        name = json!(name),
    )
}

/// The router given, with the manifest on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_web_app_manifest<S>(router: Router<S>, assets: Arc<Assets>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        MANIFEST_PATH,
        get(move |request: Request| async move {
            let website = website_of(request.extensions());
            if website.is_try() {
                return not_there();
            }
            let mut answer = (
                [
                    (CACHE_CONTROL, format!("public, max-age={A_DAY}")),
                    (
                        CONTENT_TYPE,
                        "application/manifest+json; charset=utf-8".to_owned(),
                    ),
                ],
                manifest_of(&assets, website, site_name_for(website)),
            )
                .into_response();
            // Each website has its own, at the same address.
            vary_by_host(answer.headers_mut());
            answer
        }),
    )
}

/// The routes given, with the links to the manifest and to the website's pictures put into the head
/// of every page they answer with, as `webAppManifest.ts` puts them in as a page is sent: every
/// page, the admin's and one saying something is not there among them, whatever drew it. Laid
/// outside what answers a failure with a page, so that those pages have them too. Not the API's
/// answers, which are not pages, and not an answer to a request for no website, which has no
/// pictures to name.
pub fn link_the_manifest<S>(router: Router<S>, assets: Arc<Assets>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(move |request: Request, next: Next| {
        let assets = Arc::clone(&assets);
        async move {
            let of_the_api = is_the_api(request.uri().path());
            let answer = next.run(request).await;
            if of_the_api {
                return answer;
            }
            linked(&assets, answer).await
        }
    }))
}

// "/api" and everything beneath it, but not an address that only begins the same way, as
// `isTheApi` reads it for the TypeScript site. The page that says /api itself is not there is
// left without the links there, and is here, so that the two sites answer alike.
fn is_the_api(path: &str) -> bool {
    path.strip_prefix("/api")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

async fn linked(assets: &Assets, answer: Response) -> Response {
    let placed = answer.extensions().get::<Placed>().copied();
    let is_a_page = answer
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("text/html"));
    let Some(placed) =
        placed.filter(|_| is_a_page && answer.status() != StatusCode::MISDIRECTED_REQUEST)
    else {
        return answer;
    };
    let (mut parts, body) = answer.into_parts();
    // A page is drawn whole before it is sent, so reading it whole costs nothing a stream would
    // have saved.
    // A page that cannot be read whole has nothing left to send, and is past what answers a
    // failure with a page, so it is said here, as that would have said it, and sent as it ended.
    let page = match to_bytes(body, usize::MAX).await {
        Ok(page) => page,
        Err(failure) => {
            tracing::error!(err.message = %failure, "A page could not be read to link the manifest.");
            parts.headers.remove(CONTENT_LENGTH);
            return Response::from_parts(parts, Body::empty());
        }
    };
    let Some(at) = std::str::from_utf8(&page)
        .ok()
        .and_then(|page| page.find(HEAD_END))
    else {
        return Response::from_parts(parts, Body::from(page));
    };
    let website = placed.served_as.counts_as();
    let tags = head_links(assets, website);
    let mut said = Vec::with_capacity(page.len() + tags.len());
    said.extend_from_slice(&page[..at]);
    said.extend_from_slice(tags.as_bytes());
    said.extend_from_slice(b"  ");
    said.extend_from_slice(&page[at..]);
    // The length the page was drawn with is no longer its length.
    parts.headers.remove(CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(said))
}

// The links that go into the head of a page of `website`, each on a line of its own: the picture
// for a browser's tab, and but for a try website, the manifest, the picture for an iPhone's home
// screen, and the colour a browser draws its bars in, light and dark. The colour follows what the
// reader's machine prefers, as the TypeScript site's does, and not the theme they chose on the
// site.
fn head_links(assets: &Assets, website: Website) -> String {
    let picture = |file: &str| escape(&picture_of(assets, website.site(), file));
    let mut tags = vec![format!(
        r#"<link rel="icon" type="image/png" sizes="32x32" href="{}" />"#,
        picture("favicon-32x32.png")
    )];
    if !website.is_try() {
        tags.extend([
            format!(r#"<link rel="manifest" href="{MANIFEST_PATH}" />"#),
            format!(
                r#"<link rel="apple-touch-icon" href="{}" />"#,
                picture("apple-icon-180x180.png")
            ),
            format!(
                r#"<meta name="theme-color" content="{BARS_IN_LIGHT}" media="(prefers-color-scheme: light)" />"#
            ),
            format!(
                r#"<meta name="theme-color" content="{BARS_IN_DARK}" media="(prefers-color-scheme: dark)" />"#
            ),
        ]);
    }
    tags.iter().fold(String::new(), |mut written, tag| {
        let _ = writeln!(written, "    {tag}");
        written
    })
}

/// Where the help says how the site is put on a home screen.
pub const HOME_SCREEN_HELP_PATH: &str = "/help/readers/home-screen";

// The link to the help that says how the site is put on the home screen, which every reader is
// offered and not only one whose browser can install the site: a browser that never says it
// can, such as Safari on an iPhone, is the one that has most need of being told how
// (homeScreenLink.feature). It is not worked out from which phone the reader has, which goes
// wrong each time a phone or a browser changes, and misses the reader it matters most to.
fn home_screen_help(speaking: &Speaking<'_>) -> String {
    format!(
        r#"<a class="home-screen-help" href="{HOME_SCREEN_HELP_PATH}">{}</a>"#,
        escape(&speaking.say("footer.addToHomeScreen", &HashMap::new()))
    )
}

// Shows the button in place of the link once the browser says the site can be installed, and
// puts the link back where the offer is turned down. Written without arrow functions, const or
// template strings, like the other scripts on the page, for the older tablets the site is still
// read on; the TypeScript site's to the letter.
const INSTALL_SCRIPT: &str = r#"          <script>
            (function () {
              var button = document.currentScript.previousElementSibling;
              var link = button.parentElement.querySelector(".home-screen-help");
              var offer = null;
              var settled = false;
              var showLink = function (shown) {
                if (link) link.hidden = !shown;
              };
              var installed =
                (window.matchMedia &&
                  window.matchMedia("(display-mode: standalone)").matches) ||
                window.navigator.standalone === true;
              if (installed) {
                showLink(false);
                return;
              }
              window.addEventListener("beforeinstallprompt", function (event) {
                // Without this the browser shows its own prompt at once,
                // and the button is the reader's to press instead.
                event.preventDefault();
                offer = event;
                button.hidden = false;
                showLink(false);
              });
              window.addEventListener("appinstalled", function () {
                settled = true;
                offer = null;
                button.hidden = true;
                showLink(false);
              });
              var turnedDown = function () {
                if (!settled) showLink(true);
              };
              button.addEventListener("click", function () {
                var given = offer;
                if (given === null) return;
                offer = null;
                button.hidden = true;
                // A browser may refuse even for a press, by throwing or by
                // refusing what it gives back, and a refusal is the offer turned
                // down and not an error to leave for the console. The link is
                // what is left, so a refusal that is not seen leaves nothing.
                var shown;
                try {
                  shown = given.prompt();
                } catch (refused) {
                  turnedDown();
                  return;
                }
                if (shown && shown.catch) shown.catch(turnedDown);
                if (given.userChoice && given.userChoice.then) {
                  given.userChoice.then(function (choice) {
                    if (choice.outcome !== "accepted") turnedDown();
                  }, turnedDown);
                }
              });
            })();
          </script>"#;

/// The link, the button that offers to install the site, and the script that shows the one in
/// place of the other.
///
/// The button is hidden until the browser says the site can be installed, so that it is never a
/// button that does nothing, and it takes the link's place while it is there, since a link
/// beside a button that already does it would be a second way to the same place and a longer
/// one. It is an addition to the page as the text size is: without scripting there is no button,
/// and the link is what there is. It is used once, since a browser lets an offer be used once. A
/// reader who turns the offer down has still not put the site there and the browser will not
/// offer again at once, so the link comes back; one who accepts has, and has neither. A site
/// already open as an installed app has nothing to offer.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn install_offer(speaking: &Speaking<'_>) -> String {
    format!(
        r#"
          {}
          <button type="button" class="install-site" hidden>{}</button>
{INSTALL_SCRIPT}"#,
        home_screen_help(speaking),
        escape(&speaking.say("footer.installSite", &HashMap::new())),
    )
}
