//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`:
//! the page drawn and sent, or refused, and not sent again where the reader has it already.

use std::collections::HashMap;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, VARY};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::refused::Refused;
use sha2::{Digest, Sha256};

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

// The kinds of refusal that are a filter that cannot be: the operations' own, and the filter's and
// what it is made of. Named, rather than every refusal taken, since the database being out of
// reach is a refusal too, and that is the site's to answer as it answers every page.
const THE_FILTERS_KINDS: &[&str] = &[
    "RecentResults",
    "UpcomingTournaments",
    "TournamentYears",
    "TournamentsInYear",
    "TournamentsInDays",
    "TournamentFilter",
    "Website",
    "Sport",
    "Country",
    "Region",
];

/// The code a filter that cannot be was refused with, or nothing where `failure` is not that: a
/// filter that cannot be is the reader's mistake, as a request that breaks its rules is (errors.rs).
#[must_use]
pub fn refused_with(failure: &Failure) -> Option<&'static str> {
    let code = failure.downcast_ref::<Refused>()?.code();
    let (kind, _) = code.split_once('.')?;
    THE_FILTERS_KINDS.contains(&kind).then_some(code)
}

/// What varies between the pages of lists in the shell they are drawn in.
#[derive(Debug)]
pub struct Page<'a> {
    /// The title.
    pub title: &'a str,
    /// What the page is, for whatever describes it to a reader before they open it, where it says.
    pub description: Option<&'a str>,
    /// Where in the primary navigation the page is, if anywhere.
    pub current_path: Option<&'a str>,
    /// The page's address, as it was asked for.
    pub path: &'a str,
    /// The years, and the address of the rules that fit them, where there are any.
    pub years: Option<&'a (String, String)>,
}

/// `body` drawn in the shell, as `page` says, for the request with `extensions`.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn drawn(pages: &PublicPages, extensions: &Extensions, page: &Page<'_>, body: &str) -> String {
    render(
        &pages.assets,
        &Shell {
            title: page.title,
            description: page.description,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: page.years.map(|(bar, _)| bar.as_str()),
            stylesheet: page.years.map(|(_, address)| address.as_str()),
            current_path: page.current_path,
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: page.path,
            frame: Frame::Panel,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    )
}

// A page is drawn from the reader's cookies and the languages their browser asks for, so it is
// sent with what every other page is sent with: a cache that kept one would hand the next reader a
// page saying they are somebody.
fn as_a_page(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    headers.insert(VARY, HeaderValue::from_static("Cookie, Accept-Language"));
    response
}

/// The page saying the reader's filter was refused with `code`, drawn as `page` says, in the
/// reader's language, with the code for whatever reads the page rather than looks at it.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn sent_refused(
    pages: &PublicPages,
    extensions: &Extensions,
    page: &Page<'_>,
    code: &str,
) -> Response {
    tracing::info!(details = %serde_json::json!({ "code": code }), "Request refused");
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let body = format!(
        r#"          <h1>{}</h1>
          <p class="page-refused" data-refused="{}">{}</p>
          <p><a href="/">{}</a></p>"#,
        escape(&speaking.say("errors.refused", &nothing)),
        escape(code),
        escape(&speaking.say("errors.refusedDetail", &nothing)),
        escape(&speaking.say(
            "errors.backHome",
            &HashMap::from([("siteName", site_name_of(extensions))])
        )),
    );
    let refused = Page {
        years: None,
        ..*page
    };
    as_a_page(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            drawn(pages, extensions, &refused, &body),
        )
            .into_response(),
    )
}

/// What a part of a page fetched alone, as a year's month is, says where the reader's filter was
/// refused with `code`: the reason and nothing round it, for the page that asked to show in its
/// place, with the code for whatever reads it rather than looks at it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn sent_refused_alone(speaking: &Speaking<'_>, code: &str) -> Response {
    tracing::info!(details = %serde_json::json!({ "code": code }), "Request refused");
    let nothing = HashMap::new();
    as_a_page(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            format!(
                r#"<p class="page-refused" data-refused="{}">{}</p>"#,
                escape(code),
                escape(&speaking.say("errors.refusedDetail", &nothing)),
            ),
        )
            .into_response(),
    )
}

// An If-None-Match may carry several tags, and a weak validator's W/ prefix says only how the tag
// was derived, not which entity it names.
fn matches(header: Option<&HeaderValue>, etag: &str) -> bool {
    header
        .and_then(|header| header.to_str().ok())
        .is_some_and(|header| {
            header.split(',').any(|candidate| {
                let candidate = candidate.trim();
                let candidate = candidate.strip_prefix("W/").unwrap_or(candidate);
                candidate == "*" || candidate == etag
            })
        })
}

/// `html`, tagged by what it is so that a page unchanged is not sent again to a request that
/// carried `headers` saying it has it.
#[must_use]
pub fn sent_page(headers: &HeaderMap, html: String) -> Response {
    let digest = URL_SAFE_NO_PAD.encode(Sha256::digest(html.as_bytes()));
    let etag = format!("\"{}\"", &digest[..27]);
    let response = if matches(headers.get(IF_NONE_MATCH), &etag) {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        (
            StatusCode::OK,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            html,
        )
            .into_response()
    };
    let mut response = as_a_page(response);
    if let Ok(etag) = HeaderValue::from_str(&etag) {
        response.headers_mut().insert(ETAG, etag);
    }
    response
}
