//! What a link to a page shows, and the one address a page is known by, put into each page as it
//! is sent, before the head's closing tag, rather than drawn by each page as it is rendered: a
//! canonical link and a preview that every page had to remember are ones the next page forgets
//! (canonicalLink.feature, pageDescription.feature). `pagePreview.ts` does it with a hook on what
//! Fastify sends; here it is a layer over the router.
//!
//! The page's own words, its title and any description it gave itself, are read out of what it
//! drew, so that what is previewed is what is on the page and the two cannot come to say
//! different things. A page that gave no description says what the site is, which is also what
//! every page with nothing to say of itself says.
//!
//! Only for a page a reader is sent to: an answer that is not a page, or is not found, is none,
//! and nor are the admin and the API, which are not for a search engine to find. Nor is an answer
//! placed on no website, the health check's, since there is no website for it to name.
//!
//! It is laid over the placing, and reads the website and the language from what the answer
//! carries of them (site.rs, language.rs), so that it sees the answer as it leaves every part
//! that draws a page and the address it names is the website's own, worked out from what the
//! request was placed on and never from the host it was sent with.

use std::collections::HashMap;
use std::fmt::Write as _;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};

use crate::errors::Failed;
use crate::escape::escape;
use crate::language::speaking_of;
use crate::site::{Placed, site_name_for};

// How each language is written in the places that read Open Graph, which want a language and a
// country: "en_US". Kept here rather than in a language's own file, since it is for the preview
// and no page shows it. A language not here is previewed as English, as `pagePreview.ts` does.
const LOCALES: &[(&str, &str)] = &[
    ("af", "af_ZA"),
    ("ar-EG", "ar_EG"),
    ("cs", "cs_CZ"),
    ("cy", "cy_GB"),
    ("de", "de_DE"),
    ("el", "el_GR"),
    ("en", "en_US"),
    ("es", "es_ES"),
    ("lv", "lv_LV"),
    ("nb", "nb_NO"),
    ("pt", "pt_PT"),
    ("sv", "sv_SE"),
];

const HEAD_END: &str = "</head>";
const DESCRIPTION: &str = r#"<meta name="description" content=""#;

/// The router given, with every page a reader is sent to given its canonical link and its
/// preview as it is sent. A route, a fallback or a router merged or nested after this is not
/// covered, so it is laid once the pages are on the router, and over the placing, whose
/// website it reads from the answer.
pub fn preview_pages<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(previewed))
}

async fn previewed(request: Request, next: Next) -> Response {
    // The path alone: what follows a "?" is how the reader asked to see the page, and not which
    // page it is.
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    let Some(&Placed { served_as }) = response.extensions().get::<Placed>() else {
        return response;
    };
    let is_page = response.status() == StatusCode::OK
        && response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|written| written.to_str().ok())
            .is_some_and(|written| written.starts_with("text/html"));
    if !is_page || !is_for_readers(&path) {
        return response;
    }

    let (mut parts, body) = response.into_parts();
    // The length it was sent with is for the page without the tags. Taken off whatever is sent
    // in the end, since an answer to a HEAD request reaches here with its body already emptied
    // and its length that of the page without them, which would then differ from the GET's.
    parts.headers.remove(CONTENT_LENGTH);
    // A page is drawn whole before it is sent, so there is no limit worth setting on reading it
    // back: it is in memory already.
    let bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(error) => {
            // With what the answer carried, so that the error page laid outside is drawn in the
            // reader's language and on their website, which it reads from the answer.
            let mut failed = Failed(Box::new(error)).into_response();
            failed.extensions_mut().extend(parts.extensions);
            return failed;
        }
    };
    let Ok(page) = String::from_utf8(bytes.to_vec()) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    let Some(head_end) = page.find(HEAD_END) else {
        return Response::from_parts(parts, Body::from(page));
    };

    let speaking = speaking_of(&parts.extensions);
    let site_name = site_name_for(served_as.counts_as());
    // Both as the page wrote them, so already escaped.
    let named = title_of(&page).map_or_else(|| escape(site_name), str::to_owned);
    let given = description_of(&page);
    let said = given.map_or_else(
        || {
            escape(&speaking.say(
                "meta.description",
                &HashMap::from([("siteName", site_name)]),
            ))
        },
        str::to_owned,
    );
    let address = escape(&format!("{}{path}", served_as.address()));
    let locale = LOCALES
        .iter()
        .find(|(tag, _)| *tag == speaking.language.tag)
        .map_or("en_US", |(_, locale)| locale);

    let mut tags = Vec::new();
    if given.is_none() {
        tags.push(format!(r#"<meta name="description" content="{said}" />"#));
    }
    tags.extend([
        format!(r#"<link rel="canonical" href="{address}" />"#),
        r#"<meta property="og:type" content="website" />"#.to_owned(),
        format!(
            r#"<meta property="og:site_name" content="{}" />"#,
            escape(site_name)
        ),
        format!(r#"<meta property="og:title" content="{named}" />"#),
        format!(r#"<meta property="og:description" content="{said}" />"#),
        format!(r#"<meta property="og:url" content="{address}" />"#),
        format!(
            r#"<meta property="og:locale" content="{}" />"#,
            escape(locale)
        ),
        r#"<meta name="twitter:card" content="summary" />"#.to_owned(),
    ]);
    let written = tags.iter().fold(String::new(), |mut written, tag| {
        let _ = writeln!(written, "    {tag}");
        written
    });
    let sent = format!("{}{written}  {}", &page[..head_end], &page[head_end..]);

    Response::from_parts(parts, Body::from(sent))
}

// Not the admin and not the API, which are not for a search engine to find.
fn is_for_readers(path: &str) -> bool {
    !["/admin", "/api"].iter().any(|kept| {
        path.strip_prefix(kept)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

// Taken as the page wrote it, still escaped, since it is written into an attribute as it is. The
// first is the head's, which the shell writes before anything in the body could hold another.
fn title_of(page: &str) -> Option<&str> {
    let start = page.find("<title>")? + "<title>".len();
    let rest = &page[start..];
    let end = rest.find('<')?;
    rest[end..].starts_with("</title>").then(|| &rest[..end])
}

// Read up to the first quotation mark, which escaping leaves none of inside what a page says:
// so it is what the page said, still escaped, and not a part of it.
fn description_of(page: &str) -> Option<&str> {
    let start = page.find(DESCRIPTION)? + DESCRIPTION.len();
    let rest = &page[start..];
    rest.find('"').map(|end| &rest[..end])
}
