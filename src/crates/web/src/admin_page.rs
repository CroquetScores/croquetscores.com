//! The admin: the React application Vite builds into `dist/admin`, served from there as the
//! TypeScript site serves it (`registerAdmin` in `server.ts`), and said into as it is sent, as
//! `adminPage.ts` says into it.
//!
//! The page is built ahead of time, so it cannot know what is only known once a request has come
//! in: what the site is called, whether it is a try website, who is reading, which language they
//! read, and whether they chose light or dark. Every other page is told those as it is drawn
//! (layout.rs), and this one is told them here, into the built file, rather than the admin asking
//! for them once it is running, which would draw it once in the machine's colours and then again
//! in the reader's, and would need the theme cookie readable by a script, which it is kept from
//! being (theme.rs).
//!
//! Only what Vite puts in `assets/` is served as it was built, by the names it was built with.
//! Every other address beneath `/admin/` is the page, which the admin draws whichever screen the
//! address names on, so that a deep link reloads rather than being not there.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, LOCATION, VARY};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_domain::tournaments::value_objects::website::Website;
use sha2::{Digest, Sha256};

use crate::account_menu::AccountMenu;
use crate::assets::content_type_of;
use crate::errors::{Failed, WithStatus, not_there};
use crate::escape::escape;
use crate::help_library::HelpLibrary;
use crate::language::{Speaking, direction_attribute, speaking_of};
use crate::layout::{SiteBar, SiteFooter, site_bar, site_footer, try_website_banner};
use crate::public::profile::to_sign_in;
use crate::reader::{has_password, is_administrator, reader_known, signed_in};
use crate::site::{site_name_of, website_of};
use crate::text_size_script::TEXT_SIZE_SCRIPT;
use crate::theme::{Theme, theme_of};
use crate::whats_new::{AlertKind, release_of, whats_new_alert};

/// Where the admin finds its words, in the page it is served in.
pub const ADMIN_WORDS_ID: &str = "admin-words";

/// Where the admin finds the build it was loaded as, in the same page.
pub const ADMIN_BUILD_ID: &str = "admin-build";

/// The header every answer of the API names the build being served in (newerBuild.feature).
pub const ADMIN_BUILD_HEADER: &str = "x-admin-build";

/// What the build is named where the admin has not been built.
const NOT_BUILT: &str = "not built";

/// What the build is named once the test control has said the site was deployed again: anything
/// that is not what the admin was built to, as `server.ts` names it.
const BUILT_AGAIN: &str = "built-again-by-the-control";

/// The build the site is serving, which the admin's page is named as and every answer of the API
/// names: what the admin was built to, unless the test control has said the site has been deployed
/// again since, which is how a scenario deploys it without building anything (newerBuild.feature).
#[derive(Debug)]
pub struct AdminBuild {
    built: String,
    deployed_again: AtomicBool,
}

impl AdminBuild {
    /// The build of an admin that was built to `built`.
    #[must_use]
    pub fn built_to(built: String) -> Self {
        Self {
            built,
            deployed_again: AtomicBool::new(false),
        }
    }

    /// The build of a site whose admin has not been built.
    #[must_use]
    pub fn not_built() -> Self {
        Self::built_to(NOT_BUILT.to_owned())
    }

    /// What the build is named now.
    #[must_use]
    pub fn named(&self) -> &str {
        if self.deployed_again.load(Ordering::Relaxed) {
            BUILT_AGAIN
        } else {
            &self.built
        }
    }

    /// Says the site has been deployed again since the admin was built.
    pub fn deploy_again(&self) {
        self.deployed_again.store(true, Ordering::Relaxed);
    }

    /// Says it has not, as it is when the site starts: a deploy is something one scenario says
    /// happened, and left standing, the next scenario's page would be sent as the build the site
    /// now names, and a deploy of its own would change nothing for it to be offered.
    pub fn forget_deploying_again(&self) {
        self.deployed_again.store(false, Ordering::Relaxed);
    }
}

/// Where the files Vite built are served from.
const ADMIN_ASSETS_PATH: &str = "/admin/assets/";

/// How the admin's files are kept: by anybody, and checked again each time they are used, as the
/// TypeScript site's static files are sent. Their names change with each build, but nothing here
/// says which names are current, so none is promised to stay.
const CHECKED_EACH_TIME: &str = "public, max-age=0";

// What the admin says: its own words, and the refusals of what it creates and changes, which are
// keyed by their codes as every form's are, and of the filter the public pages narrow their
// tournaments by, which the admin's list uses as well. Not every word the site has, most of which
// are the public pages' and the emails', and would be sent with every page of the admin for
// nothing. The same beginnings as `saidByTheAdmin` in `adminPage.ts`, which is a pattern there; a
// beginning with no dot after it takes in every code that starts so, as the pattern does.
const SAID_BY_THE_ADMIN: [&str; 34] = [
    "admin.",
    "tournamentList.filter.",
    "tournamentsInDays.",
    "Tournament",
    "CreateTournament.",
    "UpdateTournament.",
    "ReadOnlyDate.",
    "EmailAddress.",
    "AddManager.",
    "AddPair.",
    "AddPlayers.",
    "AddScorer.",
    "PersonName.",
    "Competition",
    "BestOf.",
    "KnockoutDraw.",
    "Game.",
    "Score.",
    "ScoringFraction.",
    "Team",
    "ExpectedMatches.",
    "TestGroup.",
    "AddTest.",
    "UpdateTest.",
    "ManagerNote",
    "EditManagerNote.",
    "DeleteManagerNote.",
    "AddRole.",
    "RemoveRole.",
    "AccountsWithRole.",
    "Account.NotAnAdministrator",
    "WorldRankingLists.",
    "EmergencyAccess.",
    "DeleteTournament.",
];

// The pattern in `adminPage.ts` writes this one with an unescaped dot, which takes any one
// character after it, so it is held to that here rather than to a dot.
const DATABASE_ACCESS: &str = "DatabaseAccess";

fn said_by_the_admin(key: &str) -> bool {
    SAID_BY_THE_ADMIN.iter().any(|start| key.starts_with(start))
        || key
            .strip_prefix(DATABASE_ACCESS)
            .is_some_and(|rest| !rest.is_empty())
}

/// What the admin's page is sent with besides the request.
#[derive(Debug)]
pub struct AdminPage {
    /// The page as Vite built it.
    built: String,
    /// Where in it each thing is said into.
    places: Places,
    /// What the admin was built to ([`build_of`]), unless the site has been said to be deployed
    /// again since.
    build: Arc<AdminBuild>,
    /// The files Vite put in `assets/`, by the name each is asked for by.
    files: HashMap<String, PathBuf>,
    /// Who administers the site, which the footer offers a bug to be reported to.
    pub administrator_email_address: String,
    /// What the administrator is called, for the words that say who to contact.
    pub administrator_name: String,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
    /// The help, whose page of what's new for the people who run tournaments the admin's first
    /// page announces.
    pub help: HelpLibrary,
}

/// Where in the built page each thing is said into, found once, as the site starts.
#[derive(Debug, Clone, Copy)]
struct Places {
    /// Where `<html` begins, and its `>`.
    html: (usize, usize),
    /// Where `<title>` begins, and where its `</title>` ends.
    title: (usize, usize),
    /// Where `<body` begins, and its `>`.
    body: (usize, usize),
    /// Where the first `</body>` begins.
    body_end: usize,
}

impl AdminPage {
    /// The build the admin's page is named as, and every answer of the API names.
    #[must_use]
    pub fn build(&self) -> Arc<AdminBuild> {
        Arc::clone(&self.build)
    }
}

/// The admin as it was built into `root`, or nothing where it has not been built.
///
/// # Errors
///
/// Where the built page has no `<html>`, `<title>`, `<body>` or `</body>` to say into, or has
/// them in another order than that, which stops the site starting rather than serving an admin
/// that quietly lost its header or its banner, or where what was built cannot be read.
pub fn read_admin(
    root: &Path,
    administrator_email_address: String,
    administrator_name: String,
    version: Option<u64>,
    help: HelpLibrary,
) -> io::Result<Option<AdminPage>> {
    let page = root.join("index.html");
    if !page.exists() {
        return Ok(None);
    }
    let built = std::fs::read_to_string(&page)?;
    let places = places_in(&built)?;
    let mut files = HashMap::new();
    let assets = root.join("assets");
    if assets.is_dir() {
        for entry in std::fs::read_dir(&assets)? {
            let entry = entry?;
            // Only the files Vite wrote directly in assets/, which is all it writes there, each
            // asked for by its own name, so that nothing asked can reach anything else.
            if let (true, Ok(name)) = (
                entry.file_type()?.is_file(),
                entry.file_name().into_string(),
            ) {
                files.insert(name, entry.path());
            }
        }
    }
    Ok(Some(AdminPage {
        build: Arc::new(AdminBuild::built_to(build_of(&built))),
        built,
        places,
        files,
        administrator_email_address,
        administrator_name,
        version,
        help,
    }))
}

fn places_in(built: &str) -> io::Result<Places> {
    let (html, title, body, body_end) = (
        tag_at(built, "<html"),
        title_at(built),
        tag_at(built, "<body"),
        built.find("</body>"),
    );
    let missing: Vec<&str> = [
        ("<html>", html.is_some()),
        ("<title>", title.is_some()),
        ("<body>", body.is_some()),
        ("</body>", body_end.is_some()),
    ]
    .into_iter()
    .filter_map(|(tag, found)| (!found).then_some(tag))
    .collect();
    let refused = |why: String| io::Error::new(io::ErrorKind::InvalidData, why);
    let (Some(html), Some(title), Some(body), Some(body_end)) = (html, title, body, body_end)
    else {
        return Err(refused(format!(
            "The admin's built page has no {} to render into.",
            missing.join(", ")
        )));
    };
    // The page is put together from the pieces between them, so they have to come in the order a
    // page has them, which a build that put a title in its body would not.
    if !(html.1 < title.0 && title.1 <= body.0 && body.1 < body_end) {
        return Err(refused(
            "The admin's built page does not have its <html>, <title>, <body> and </body> in that \
             order."
                .to_owned(),
        ));
    }
    Ok(Places {
        html,
        title,
        body,
        body_end,
    })
}

/// What the admin was built to, which changes whenever the admin does: the built page names the
/// files Vite hashed, so a hash of the page is a hash of them. Not the site's own version, which
/// changes with a deploy that left the admin as it was, and would have every open tab offered a
/// reload for nothing.
fn build_of(page: &str) -> String {
    let hash = Sha256::digest(page.as_bytes());
    hash.iter().take(8).fold(String::new(), |mut build, byte| {
        let _ = write!(build, "{byte:02x}");
        build
    })
}

// Where an opening tag such as `<html` first begins and where its `>` is, as the pattern
// `<html([^>]*)>` finds it.
fn tag_at(page: &str, opening: &str) -> Option<(usize, usize)> {
    let start = page.find(opening)?;
    let end = start + opening.len() + page[start + opening.len()..].find('>')?;
    Some((start, end))
}

// Where `<title>` begins and its `</title>` ends, as the pattern `<title>([^<]*)<\/title>` finds
// it: with nothing in between that opens a tag.
fn title_at(page: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(found) = page[from..].find("<title>") {
        let start = from + found;
        let inside = start + "<title>".len();
        let close = inside + page[inside..].find('<')?;
        if page[close..].starts_with("</title>") {
            return Some((start, close + "</title>".len()));
        }
        from = inside;
    }
    None
}

/// The router given, with the admin on it: its files, and its page at every other address beneath
/// `/admin/`, or where it has not been built, an answer that says so at every one of them.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_admin<S>(router: Router<S>, admin: Option<Arc<AdminPage>>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let Some(admin) = admin else {
        // A fresh clone has not built the admin yet. Said so, rather than not there, as though
        // /admin were not a thing the site has.
        let not_built = || async {
            Failed(Box::new(WithStatus::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "The admin SPA has not been built.",
            )))
        };
        return router
            .route("/admin", get(not_built))
            .route("/admin/", get(not_built))
            .route("/admin/{*rest}", get(not_built));
    };
    let page = Arc::clone(&admin);
    router
        .route(
            "/admin",
            get(|| async { (StatusCode::PERMANENT_REDIRECT, [(LOCATION, "/admin/")]) }),
        )
        .route(
            "/admin/",
            get(move |request: Request| async move { served(&page, request).await }),
        )
        .route(
            "/admin/{*rest}",
            get(move |request: Request| async move { served(&admin, request).await }),
        )
}

/// The routes given, with every answer of the API naming the build the site is serving, so that an
/// admin left open across a deploy learns of it (newerBuild.feature): `/api/v1` as well as
/// `/api/site`, since the website's own pages call it to change things and an admin learns of a
/// deploy from any answer. Laid over the routes once they are all on the router, so that an answer
/// that is not there or failed names it too, as the TypeScript site's hook on every answer does.
/// The build is asked as each answer is sent, since the test control can say the site has been
/// deployed again since it started.
pub fn name_the_build<S>(router: Router<S>, build: Arc<AdminBuild>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(move |request: Request, next: Next| {
        let build = Arc::clone(&build);
        async move {
            let path = request.uri().path();
            let of_the_api = path.starts_with("/api/site/") || path.starts_with("/api/v1/");
            let mut answer = next.run(request).await;
            // Made of hexadecimal digits, or is NOT_BUILT or BUILT_AGAIN, any of which a header
            // can carry.
            if of_the_api && let Ok(named) = HeaderValue::from_str(build.named()) {
                answer
                    .headers_mut()
                    .insert(HeaderName::from_static(ADMIN_BUILD_HEADER), named);
            }
            answer
        }
    }))
}

// A file Vite built, or else the page; the page for a reader signed in, and the administrator's
// pages for an administrator.
async fn served(admin: &AdminPage, request: Request) -> Response {
    let (asked, _) = request.into_parts();
    let path = asked.uri.path();
    if let Some(file) = path
        .strip_prefix(ADMIN_ASSETS_PATH)
        .and_then(|name| admin.files.get(name))
    {
        return served_file(file, path, asked.headers.get(IF_NONE_MATCH)).await;
    }
    // Nothing in the admin is anybody's but the reader's own, so a reader who is not signed in is
    // sent to sign in first, and brought back to the address they asked for, as every page of an
    // account's own does.
    let extensions = &asked.extensions;
    if !signed_in(extensions) {
        return to_sign_in(&asked);
    }
    // The administrator's pages are nobody's own, so being signed in is not enough for them
    // (administrator.feature). Not there rather than refused, so that they do not announce
    // themselves to whoever may not open them.
    if administrators_only(path) && !is_administrator(extensions) {
        return not_there();
    }
    let address = address_of(&asked.uri);
    // Only the admin's first page tells a reader of what's new: a reader going somewhere deeper has
    // said where they are going.
    let alert = if path == "/admin/" {
        let speaking = speaking_of(extensions);
        let first = speaking.offered.first().map(|first| first.tag);
        match release_of(&admin.help, first, AlertKind::Admin).await {
            Ok(released) => whats_new_alert(
                &asked.headers,
                &speaking,
                AlertKind::Admin,
                released.as_deref(),
                &address,
            ),
            Err(failure) => return Failed(Box::new(failure)).into_response(),
        }
    } else {
        String::new()
    };
    let drawn = admin_page(admin, &asked.extensions, &address, &alert);
    (
        StatusCode::OK,
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

fn address_of(uri: &axum::http::Uri) -> String {
    uri.path_and_query()
        .map_or_else(|| uri.path().to_owned(), ToString::to_string)
}

// Read when it is asked for, as the TypeScript site's static files are, and not held, without
// holding up the thread other requests are answered on, as the site's own files are read. Each is
// told with a tag made of its size and when it was last changed, as `send` tags what fastify-static
// serves, so that a browser checking again a file it kept, which it does each time the page names
// it, is told it has not changed rather than sent it again.
async fn served_file(file: &Path, path: &str, kept: Option<&HeaderValue>) -> Response {
    let read = async {
        let about = tokio::fs::metadata(file).await?;
        let changed = about
            .modified()?
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let tag = format!("W/\"{:x}-{changed:x}\"", about.len());
        let unchanged = kept
            .and_then(|kept| kept.to_str().ok())
            .is_some_and(|kept| {
                kept.split(',')
                    .any(|one| one.trim() == tag || one.trim() == "*")
            });
        let contents = if unchanged {
            None
        } else {
            Some(tokio::fs::read(file).await?)
        };
        io::Result::Ok((tag, contents))
    };
    match read.await {
        Ok((tag, contents)) => {
            let headers = [
                (CONTENT_TYPE, content_type_of(path).to_owned()),
                (CACHE_CONTROL, CHECKED_EACH_TIME.to_owned()),
                (ETAG, tag),
            ];
            match contents {
                Some(contents) => (headers, contents).into_response(),
                None => (StatusCode::NOT_MODIFIED, headers).into_response(),
            }
        }
        // A file that has gone since the site started is a fault of the deploy, not of the reader.
        Err(failure) => Failed(Box::new(failure)).into_response(),
    }
}

// /admin/administrator and everything beneath it, but not an address that only begins the same
// way, such as /admin/administrators; and the page of a tournament's events, which is the
// administrator's though it is found beneath the tournament (events.feature). As the pattern
// `administratorsOnly` in `server.ts` reads the address, whose query a path does not hold.
fn administrators_only(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/admin/") else {
        return false;
    };
    let parts: Vec<&str> = rest.split('/').collect();
    let is_year = |part: &str| {
        part.len() == 4 && part.bytes().all(|byte| byte.is_ascii_digit()) && !part.starts_with('0')
    };
    parts.first() == Some(&"administrator")
        || (parts.len() >= 4
            && is_year(parts[0])
            && !parts[1].is_empty()
            && !parts[2].is_empty()
            && parts[3] == "events")
}

// Where a reader is sent to learn the site: the try website of the site this is, which is this one
// where it is already a try website.
fn try_address_of(website: Website) -> String {
    Website::ALL
        .into_iter()
        .find(|known| known.is_try() && known.site() == website.site())
        .unwrap_or(website)
        .address()
}

// As JSON in a script that is never run, with every < written so that no word can close the script
// it is in.
fn as_data(id: &str, said: &serde_json::Value) -> String {
    format!(
        r#"<script type="application/json" id="{id}">{}</script>"#,
        said.to_string().replace('<', "\\u003c")
    )
}

// The admin's words in the reader's language, each one the site's first language has, so that a
// word missing from the reader's is said in that one as it is on every other page.
fn admin_words(
    speaking: &Speaking<'_>,
    admin: &AdminPage,
    site_name: &str,
    try_address: &str,
    is_try: bool,
) -> String {
    // Whoever administers the site is named in the words that say who to contact, from how the
    // site is set up and not from the catalogue.
    let fill = HashMap::from([("administratorName", admin.administrator_name.as_str())]);
    let mut words: BTreeMap<String, String> = speaking.offered.first().map_or_default(|first| {
        first
            .words
            .keys()
            .filter(|key| said_by_the_admin(key))
            .map(|key| (key.clone(), speaking.say(key, &fill)))
            .collect()
    });
    // Who the page's links to email the administrator are to, which are made of them and not of
    // words, so they are given on their own; what the administrator's message about a deleted
    // tournament is begun from says of the site, which only the server knows; and whether this
    // is a try website, from the website and not from the page's markup, which a restyle could
    // change.
    for (key, said) in [
        (
            "admin.administrator.name",
            admin.administrator_name.as_str(),
        ),
        (
            "admin.administrator.emailAddress",
            admin.administrator_email_address.as_str(),
        ),
        ("admin.site.name", site_name),
        ("admin.site.tryAddress", try_address),
        ("admin.site.isTry", if is_try { "yes" } else { "no" }),
    ] {
        words.insert(key.to_owned(), said.to_owned());
    }
    as_data(ADMIN_WORDS_ID, &serde_json::json!(words))
}

// Set in the page's width, since nothing around it is a panel.
fn alert_bar(alert: &str) -> String {
    if alert.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="whats-new-bar"><div class="page">{alert}</div></div>"#)
    }
}

/// The admin's page as it is sent to whoever the request with `extensions` at `address` is from.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; or where the reader's language, and the one it falls back to, have no words for a key it
/// says, as `Speaking::say` does.
#[must_use]
pub fn admin_page(
    admin: &AdminPage,
    extensions: &axum::http::Extensions,
    address: &str,
    // The alert about what's new, already drawn, where the reader is to be told.
    alert: &str,
) -> String {
    let site_name = site_name_of(extensions);
    let theme = theme_of(extensions);
    let speaking = speaking_of(extensions);
    let website = website_of(extensions);
    let built = &admin.built;

    // Put together from the pieces between the places, in the order they come in the page.
    let Places {
        html: (html_start, html_end),
        title: (title_start, title_end),
        body: (body_start, body_end),
        body_end: found_first,
    } = admin.places;

    // In the reader's language rather than the one it was built with, since what the admin draws
    // itself, the months it dates a tournament by, is drawn in whatever the page says it is in.
    let attributes = without_lang_or_dir(&built[html_start + "<html".len()..html_end]);
    let theme_attribute = match theme {
        Theme::System => String::new(),
        chosen => format!(r#" data-theme="{}""#, chosen.name()),
    };
    let html = format!(
        r#"<html lang="{}"{}{attributes}{theme_attribute}>"#,
        escape(speaking.language.tag),
        direction_attribute(speaking.language),
    );
    let title = format!(
        "<title>{} — {}</title>\n{TEXT_SIZE_SCRIPT}",
        escape(site_name),
        escape(&speaking.say("admin.title", &HashMap::new()))
    );

    // The public pages' own header and footer, drawn by the code that draws theirs, rather than a
    // copy of each in the admin that would drift from them. Outside what the admin draws, so that
    // they are on the page before a script runs and whether or not one does.
    let banner = if website.is_try() {
        try_website_banner(&speaking, site_name)
    } else {
        String::new()
    };
    let bar = site_bar(&SiteBar {
        account: AccountMenu {
            speaking,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            // Every page of the admin is the admin to the navigation, which has one way in to it
            // however deep the reader has gone.
            current_path: Some("/admin/"),
        },
        site_name,
        tournament: None,
        page_name: None,
        search_text: None,
        with_search: false,
    });
    let body = format!(
        "{}{banner}{bar}{}{}{}",
        &built[body_start..=body_end],
        alert_bar(alert),
        admin_words(
            &speaking,
            admin,
            site_name,
            &try_address_of(website),
            website.is_try()
        ),
        as_data(ADMIN_BUILD_ID, &serde_json::json!(admin.build.named())),
    );
    // Back to the address the admin was opened at, as a choice made on a public page returns to
    // that page.
    let footer = site_footer(&SiteFooter {
        speaking,
        site_name,
        theme,
        path: address,
        try_website: website.is_try(),
        administrator_email_address: &admin.administrator_email_address,
        version: admin.version,
    });

    format!(
        "{}{html}{}{title}{}{body}{}{footer}\n  {}",
        &built[..html_start],
        &built[html_end + 1..title_start],
        &built[title_end..body_start],
        &built[body_end + 1..found_first],
        &built[found_first..],
    )
}

// The attributes of the built page's <html>, but for its own lang and dir, which the reader's
// language decides: each taken out with the space before it, as `adminPage.ts` takes out
// `\s+(?:lang|dir)="[^"]*"`.
fn without_lang_or_dir(attributes: &str) -> String {
    let mut kept = String::new();
    let mut rest = attributes;
    while let Some(first) = rest.chars().next() {
        let spaces = rest.len() - rest.trim_start().len();
        let named = &rest[spaces..];
        let taken_out = (spaces > 0)
            .then(|| {
                ["lang=\"", "dir=\""].iter().find_map(|name| {
                    let value = named.strip_prefix(name)?;
                    Some(spaces + name.len() + value.find('"')? + 1)
                })
            })
            .flatten();
        if let Some(length) = taken_out {
            rest = &rest[length..];
        } else {
            kept.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    kept
}
