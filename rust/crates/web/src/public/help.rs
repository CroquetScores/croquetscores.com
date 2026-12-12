//! The help, read in the language the rest of the site is in, as `help.ts` draws it for the
//! TypeScript site (helpPages.feature, help.feature). The pages are written once for each language and built by
//! scripts/build-help.mjs; the address of a page is the same in every language, so which one a
//! reader is shown is decided by what they chose or their browser asks for, as it is on every
//! other page, and not by the address. A page its language has not got is shown in the site's
//! first language rather than not at all: a reader asking for help has little use for an answer
//! that says there is none.
//!
//! Four pages of the help's library have addresses of their own, outside /help, and are not at one
//! beneath it as well, so that each has one address and not two: the privacy statement, the data
//! deletion policy and the two sets of terms of use (privacy.feature, dataDeletionPolicy.feature,
//! termsOfUse.feature), which are linked to from outside the help.
//!
//! The pictures are beneath /help/images, by the language that made them (help.feature).
//!
//! The first page carries the panel a question is asked in (helpLandingPage.feature), with the
//! page's title lifted out of the article to stand above it.
//!
//! Being shown a page of what's new has the alert that announces it go quiet (whatsNew.feature).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{FromRef, Path, Request, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, SET_COOKIE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::help::search_help::SearchHelp;
use sha2::{Digest, Sha256};

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::help_pages::{HELP_IMAGES_PATH, HELP_PATH};
use crate::help_search::{answer_help_question, help_address, is_javascript_space, question_asked};
use crate::language::{direction_attribute, speaking_of};
use crate::public::help_search_panel::{HelpSearched, help_search_panel};
use crate::public::{PublicPages, words_in_the_shell};
use crate::site::site_name_of;
use crate::whats_new::{alert_kind_of_page, release_of, remembering_read};

/// Where the privacy statement is, linked to from every page.
pub const PRIVACY_PATH: &str = "/privacy";
/// Where the data deletion policy is, which Facebook asks an app to give before it may sign
/// anybody in.
pub const DATA_DELETION_POLICY_PATH: &str = "/data-deletion-policy";
/// Where the terms for readers are.
pub const TERMS_OF_USE_PATH: &str = "/terms-of-use";
/// Where the terms for those who write are: beneath the admin, where most of the writing is
/// done, but not the admin's, since they are read before an account is registered.
pub const WRITERS_TERMS_OF_USE_PATH: &str = "/admin/terms-of-use";

// Each page with an address of its own, by its name in the library, with the words it ends on
// saying who to ask, where it ends on any: the privacy statement, about what is kept, the data
// deletion policy, about having it forgotten, and the terms for those who write, which is who
// something written is reported to.
const OWN_ADDRESSES: [(&str, &str, Option<&str>); 4] = [
    ("privacy", PRIVACY_PATH, Some("privacy.contact")),
    (
        "data-deletion-policy",
        DATA_DELETION_POLICY_PATH,
        Some("privacy.contact"),
    ),
    ("terms-of-use", TERMS_OF_USE_PATH, None),
    (
        "admin/terms-of-use",
        WRITERS_TERMS_OF_USE_PATH,
        Some("termsOfUse.report"),
    ),
];

/// Where the help puts the page called `name`: its own address if it has one.
#[must_use]
pub fn help_address_of(name: &str) -> String {
    OWN_ADDRESSES
        .iter()
        .find(|(own, _, _)| *own == name)
        .map_or_else(|| help_address(name), |(_, path, _)| (*path).to_owned())
}

/// The router given, with the help on it: each page that has an address of its own at that
/// address, and every other beneath /help. The first page answers a question sent by its form,
/// which it asks of the mediator the router holds.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_help_pages<S>(router: Router<S>, pages: &Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<Mediator>: FromRef<S>,
{
    let router = OWN_ADDRESSES
        .into_iter()
        .fold(router, |router, (name, path, contact)| {
            let pages = Arc::clone(pages);
            router.route(
                path,
                get(move |request: Request| async move {
                    show(&pages, request.extensions(), name, path, contact, None).await
                }),
            )
        });
    let first = Arc::clone(pages);
    let bare = Arc::clone(pages);
    let beneath = Arc::clone(pages);
    let pictures = Arc::clone(pages);
    router
        .route(
            &format!("{HELP_IMAGES_PATH}/{{*asked}}"),
            get(
                move |asked: Result<Path<String>, PathRejection>, request: Request| async move {
                    match asked {
                        Ok(Path(asked)) => {
                            show_picture(&pictures, request.extensions(), request.headers(), &asked)
                                .await
                        }
                        Err(_) => Ok(not_there()),
                    }
                },
            ),
        )
        .route(
            HELP_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    show_beneath(
                        &first,
                        &mediator,
                        request.extensions(),
                        request.headers(),
                        request.uri().query(),
                        "",
                    )
                    .await
                },
            ),
        )
        // The address with nothing after the slash is the first page, as Fastify's wildcard reads
        // it for the TypeScript site, where axum's reads nothing at all.
        .route(
            &format!("{HELP_PATH}/"),
            get(
                move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    show_beneath(
                        &bare,
                        &mediator,
                        request.extensions(),
                        request.headers(),
                        request.uri().query(),
                        "",
                    )
                    .await
                },
            ),
        )
        .route(
            &format!("{HELP_PATH}/{{*name}}"),
            // A name that is not text once decoded, such as one holding a lone %FF, is a page the
            // help cannot have, and is answered as one, in the site's own page for it, rather than
            // with axum's bare refusal. The TypeScript site answers it with Fastify's refusal of
            // the address, a 400 in JSON sent before any route of the site's is reached, which is
            // not the site speaking and not worth copying; no feature asks either.
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      name: Result<Path<String>, PathRejection>,
                      request: Request| async move {
                    match name {
                        Ok(Path(name)) => {
                            show_beneath(
                                &beneath,
                                &mediator,
                                request.extensions(),
                                request.headers(),
                                request.uri().query(),
                                &name,
                            )
                            .await
                        }
                        Err(_) => Ok(not_there()),
                    }
                },
            ),
        )
}

// The page called `name` beneath the help's own address. Trailing slashes are no part of a page's
// name, so the page is the same with them or without; and a page with an address of its own is
// not here as well, since it is linked to by that one.
//
// A name with a step that is empty, or is a dot or two, is a page at a second address: the
// library takes the dots out as it reads (help_library.rs), so "readers/../privacy" would be the
// privacy statement beneath /help, and "../en/readers" an English page said to be in the reader's
// language. No page is named so, and axum has decoded a slash or a dot written in percents by
// here, so such a name is refused here, where it is still the name the reader asked for. The
// TypeScript site does not refuse them, which no feature asks it to; this is the stricter.
//
// The first page answers the question its form sent in the query of the address, `query`, which
// is asked of `mediator`, as `help.ts` answers it at /help and at /help/ alike.
//
// Being shown a page of what's new is what has the alert go quiet, however the reader came to it,
// so the release it was is kept for the reader whose request carried `headers`: by the release the
// first language's page names, which is the one the alert goes by (whats_new.rs).
async fn show_beneath(
    pages: &PublicPages,
    mediator: &Mediator,
    extensions: &Extensions,
    headers: &HeaderMap,
    query: Option<&str>,
    name: &str,
) -> Result<Response, Failed> {
    let name = name.trim_end_matches('/');
    if (!name.is_empty() && wanders(name)) || OWN_ADDRESSES.iter().any(|(own, _, _)| *own == name) {
        return Ok(not_there());
    }
    let asked = if name.is_empty() {
        question_asked(query)
    } else {
        String::new()
    };
    let mut shown = show(
        pages,
        extensions,
        name,
        HELP_PATH,
        None,
        Some(Asking {
            mediator,
            asked: &asked,
        }),
    )
    .await?;
    if let Some(kind) = alert_kind_of_page(name)
        && shown.status() == StatusCode::OK
    {
        let first = speaking_of(extensions)
            .offered
            .first()
            .map(|first| first.tag);
        let read = release_of(&pages.help, first, kind)
            .await
            .map_err(failed)?
            .and_then(|released| remembering_read(headers, kind, &released));
        if let Some(cookie) = read.and_then(|cookie| HeaderValue::from_str(&cookie).ok()) {
            shown.headers_mut().append(SET_COOKIE, cookie);
        }
    }
    Ok(shown)
}

// What the first page is asked by its form, and what it asks the help of.
struct Asking<'a> {
    mediator: &'a Mediator,
    asked: &'a str,
}

// Whether `name` has a step that is empty, or is a dot or two, which no page or picture is named
// with, and which would reach one at a second address, or reach what is not one at all.
fn wanders(name: &str) -> bool {
    name.split('/')
        .any(|step| step.is_empty() || step == "." || step == "..")
}

// A picture, asked for as "<tag>/<name>". A picture shows the site in a language, and the address
// says which, so that the pictures of a page are those of the language the page was written in and
// not of the reader's: an English page shown to a Welsh reader names English buttons. The first
// language's picture is shown where the language asked for has none, as a page is.
async fn show_picture(
    pages: &PublicPages,
    extensions: &Extensions,
    headers: &HeaderMap,
    asked: &str,
) -> Result<Response, Failed> {
    let offered = speaking_of(extensions).offered;
    let Some((tag, name)) = asked.split_once('/') else {
        return Ok(not_there());
    };
    let (Some(first), true) = (
        offered.first(),
        offered.iter().any(|language| language.tag == tag),
    ) else {
        return Ok(not_there());
    };
    // A name with dots in it is refused as a page's is (show_beneath): "../en/x.png" would be
    // the English picture at a Welsh address, and "../../en/privacy.json" a page sent as a
    // picture, since the library keeps only to the help's folder and not to its pictures'.
    if wanders(name) {
        return Ok(not_there());
    }
    let image = match pages.help.image(tag, name).await.map_err(failed)? {
        Some(image) => Some(image),
        None if tag != first.tag => pages.help.image(first.tag, name).await.map_err(failed)?,
        None => None,
    };
    let Some(image) = image else {
        return Ok(not_there());
    };
    // Checked again rather than kept for a day: the pictures are made again under the same names,
    // and a reader should not see old ones beside new words. Named by SHA-256, which the site's
    // own files are named by (assets.rs), where `help.ts` names them by SHA-1; what the tag is
    // made of is the site's own business, and only that it changes with the picture matters.
    let tag = format!(
        "\"{}\"",
        URL_SAFE_NO_PAD.encode(Sha256::digest(&image).as_slice())
    );
    let checked = [
        (CACHE_CONTROL, "public, no-cache".to_owned()),
        (ETAG, tag.clone()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ];
    if headers
        .get(IF_NONE_MATCH)
        .is_some_and(|sent| still_has(sent.as_bytes(), &tag))
    {
        return Ok((StatusCode::NOT_MODIFIED, checked).into_response());
    }
    Ok((checked, [(CONTENT_TYPE, picture_type(name))], image).into_response())
}

// Whether what a browser or a cache sent as If-None-Match says it holds the picture tagged `tag`:
// any of a list of tags, weak or strong, since a weak match is enough for a request that only
// reads, or "*". `help.ts` matches only the one tag as sent, which a cache that sends a list
// misses; a 304 that should have been is a picture sent again, and nothing worse.
fn still_has(sent: &[u8], tag: &str) -> bool {
    String::from_utf8_lossy(sent).split(',').any(|held| {
        let held = held.trim();
        held == "*" || held.strip_prefix("W/").unwrap_or(held) == tag
    })
}

// What a picture is, by the end of its name, as the build names them; anything else is sent as
// bytes, which a browser will not take for a page since it is told not to guess (nosniff).
fn picture_type(name: &str) -> &'static str {
    let end = name
        .rsplit_once('.')
        .map_or_default(|(_, end)| end.to_ascii_lowercase());
    match end.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

async fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    name: &str,
    path: &str,
    contact: Option<&str>,
    question: Option<Asking<'_>>,
) -> Result<Response, Failed> {
    let speaking = speaking_of(extensions);
    // The reader's own language's page, and the first language's where theirs has none.
    let mut written_in = speaking.language;
    let mut page = pages
        .help
        .page(written_in.tag, name)
        .await
        .map_err(failed)?;
    if page.is_none()
        && let Some(first) = speaking.offered.first()
    {
        written_in = first;
        page = pages.help.page(first.tag, name).await.map_err(failed)?;
    }
    let Some(page) = page else {
        return Ok(not_there());
    };
    // The first page carries the panel. Its title is taken out of the article and put before the
    // panel, so that the page's first level heading is the first heading of the page and not met
    // after the panel's. It is hidden (site.css), and kept for those who cannot see the page.
    let mut body = String::new();
    let mut article = page.html.as_str();
    if name.is_empty() {
        // The answer to a question sent as a form, which is how it is asked where there is no
        // scripting, searched as the API searches it.
        let asked = question.as_ref().map_or("", |question| question.asked);
        let searched = match question.filter(|question| !question.asked.is_empty()) {
            None => HelpSearched::NotAsked,
            Some(question) => match answer_help_question(
                Some(question.asked),
                speaking.language.tag,
                speaking.offered.first().map(|first| first.tag),
                |tag, rules, query| question.mediator.query(SearchHelp { tag, rules, query }),
                help_address_of,
            )
            .await?
            {
                Ok(answers) => HelpSearched::Answered(answers),
                // Nothing else can be refused of a question already found to be one.
                Err(_) => HelpSearched::TooLong,
            },
        };
        if let Some(rest) = after_title(article) {
            article = rest;
            let _ = writeln!(
                body,
                "          <h1 class=\"help-first-title\" lang=\"{}\"{}>{}</h1>",
                escape(written_in.tag),
                direction_attribute(written_in),
                escape(&page.title),
            );
        }
        body.push_str(&help_search_panel(
            &speaking,
            site_name_of(extensions),
            asked,
            &searched,
        ));
    }
    // The article says which language it is in and which page it is, so that a reader's browser
    // and screen reader read it in the language it is written in even where the site around it
    // is in another.
    let _ = write!(
        body,
        "          <article class=\"help\" lang=\"{}\"{} data-page=\"{}\">\n{}\n          </article>",
        escape(written_in.tag),
        direction_attribute(written_in),
        escape(name),
        pictured(article, written_in.tag),
    );
    if let Some(contact) = contact {
        let administrator = &pages.administrator_email_address;
        let said = speaking.say(
            contact,
            &HashMap::from([("emailAddress", administrator.as_str())]),
        );
        let _ = write!(body, "\n          <p>{}</p>", asking(&said, administrator));
    }
    Ok(words_in_the_shell(
        pages,
        extensions,
        path,
        &page.title,
        &body,
    ))
}

// What follows the title `html` begins with, and the space after it, where it begins with one: a
// first level heading's tag, whatever is in it, up to the first that closes, as `help.ts` finds it
// (`^<h1[^>]*>[\s\S]*?<\/h1>\s*`).
fn after_title(html: &str) -> Option<&str> {
    let opened = html.strip_prefix("<h1")?;
    let inside = &opened[opened.find('>')? + 1..];
    let closed = &inside[inside.find("</h1>")? + "</h1>".len()..];
    Some(closed.trim_start_matches(is_javascript_space))
}

fn failed(failure: std::io::Error) -> Failed {
    Failed(Box::new(failure))
}

// The pictures of a page, named by the language the page was written in: a picture shows the site
// in a language, so an English page shown to a Welsh reader shows English buttons.
fn pictured(html: &str, tag: &str) -> String {
    html.replace(
        &format!("src=\"{HELP_IMAGES_PATH}/"),
        &format!("src=\"{HELP_IMAGES_PATH}/{tag}/"),
    )
}

// The sentence that says who to ask, with the address in it made a link that opens a new message
// to it. The words are the catalogue's, so the address is found in them after they are escaped,
// which is how it was put there; only where it is first found, as the TypeScript site replaces it.
fn asking(said: &str, email_address: &str) -> String {
    let address = escape(email_address);
    escape(said).replacen(
        &address,
        &format!("<a href=\"mailto:{address}\">{address}</a>"),
        1,
    )
}
