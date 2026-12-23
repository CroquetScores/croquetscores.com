//! What a failed request is answered with, in `serving/errors.rs`: the page or the body an answer
//! is.

use crate::languages::page_words::speaking_of;
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::serving::site::{Placed, site_name_of, website_of};
use crate::writing::escape::escape;
use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, VARY};
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderValue, StatusCode};
use axum::response::Response;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fmt::Write as _;

use super::api_error;
use super::mapping::{Asked, Mapping, Said};

// What the administrator is told of a request by: the moment it arrived, from the request, and
// the website it was served as, from the answer, which is where the placing leaves it for
// whatever is laid outside it.
pub(super) fn told(asked: &Asked, answered: &Extensions) -> Extensions {
    let mut told = Extensions::new();
    if let Some(requested_at) = asked.requested_at {
        told.insert(requested_at);
    }
    if let Some(placed) = answered.get::<Placed>() {
        told.insert(*placed);
    }
    told
}

// A failure said as the request asked for it said: in the public API's shape where it is that
// API's, and otherwise as the website's interface says it, `site`. `also` is what the public API
// says as well, where it has more to say than its one shape holds: every rule a request broke, as
// the website's pages need to say each beside its field, and as an app wants to show all at once.
pub(super) fn said_to(
    asked: &Asked,
    said: &Said<'_>,
    site: Value,
    also: Map<String, Value>,
) -> Value {
    if !asked.public_api() {
        return site;
    }
    let mut body = api_error(said.code, said.message, said.field);
    if let Value::Object(fields) = &mut body {
        fields.extend(also);
    }
    body
}

// The answer, made of what the failed one carried, so that what was said back on the way, a
// renewed session's cookie among it, is still sent.
pub(super) fn answer(
    mut parts: Parts,
    status: StatusCode,
    content_type: &'static str,
    body: String,
) -> Response {
    parts.status = status;
    parts.headers.remove(CONTENT_LENGTH);
    parts
        .headers
        .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    Response::from_parts(parts, Body::from(body))
}

// An error page is drawn from the reader's cookies and the languages their browser asks for,
// exactly as every other page is, and the shell it wears carries whether the reader is signed in.
// So it is sent with what every other page is sent with: a cache between the site and its readers
// that kept one would hand the next reader a page saying they are somebody. The page that says to
// wait is for the one who asked, now, and is kept by nobody.
pub(super) fn page_answer(parts: Parts, status: StatusCode, page: String) -> Response {
    let mut response = answer(parts, status, "text/html; charset=utf-8", page);
    let headers = response.headers_mut();
    let kept = if status == StatusCode::TOO_MANY_REQUESTS {
        "no-store"
    } else {
        "private, no-cache"
    };
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(kept));
    headers.insert(VARY, HeaderValue::from_static("Cookie, Accept-Language"));
    response
}

// An API failure is kept by nobody, the caller included. The API answers to a bearer token or the
// session cookie, so a failure can be about whoever asked, and unlike a page there is no going
// back to it: a program that wants to know again asks again. So there is nothing to keep it for,
// which is why this is no-store rather than the pages' private, no-cache and a vary to go with it.
pub(super) fn json_answer(parts: Parts, status: StatusCode, body: &Value) -> Response {
    let mut response = answer(
        parts,
        status,
        "application/json; charset=utf-8",
        body.to_string(),
    );
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

// `text` as JavaScript's encodeURIComponent writes it, which is how the subject and body of the
// message offered are written: every byte of what is not a letter, a digit or one of the marks
// left as they are written as a percent and its two hexadecimal digits.
pub(crate) fn encode_uri_component(text: &str) -> String {
    const LEFT_AS_THEY_ARE: &[u8] = b"-_.!~*'()";
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || LEFT_AS_THEY_ARE.contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

impl Mapping {
    // An error page is still a page of this site, so it wears the same shell and speaks the
    // reader's language. Its words are named by what they are for, and said here, so nothing
    // outside the catalogue reaches the reader.
    pub(super) fn page(
        &self,
        extensions: &Extensions,
        asked: &Asked,
        heading: &str,
        detail: Option<(&str, &HashMap<&str, &str>)>,
        more: &str,
    ) -> String {
        let speaking = speaking_of(extensions);
        let site_name = site_name_of(extensions);
        let title = speaking.say(heading, &HashMap::new());
        let mut body = format!("          <h1>{}</h1>", escape(&title));
        if let Some((detail, fill)) = detail {
            let _ = write!(
                body,
                "\n          <p>{}</p>",
                escape(&speaking.say(detail, fill))
            );
        }
        let _ = write!(
            body,
            "{more}\n          <p><a href=\"/\">{}</a></p>",
            escape(&speaking.say("errors.backHome", &HashMap::from([("siteName", site_name)])))
        );
        render(
            &self.given.assets,
            &Shell {
                title: &title,
                description: None,
                header_title: None,
                tournament: None,
                sections: None,
                current_section: None,
                secondary: None,
                stylesheet: None,
                current_path: None,
                this_year: crate::requests::requested_at::this_year_of(extensions),
                theme: theme_of(extensions),
                page_name: None,
                search_text: None,
                signed_in: signed_in(extensions),
                has_password: has_password(extensions),
                reader_known: reader_known(extensions),
                speaking,
                site_name,
                try_website: website_of(extensions).is_try(),
                path: &asked.url,
                frame: Frame::Panel,
                body: &body,
                without_scripting: None,
                administrator_email_address: &self.given.administrator,
                version: self.given.version,
            },
        )
    }
}
