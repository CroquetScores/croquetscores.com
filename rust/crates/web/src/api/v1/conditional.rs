//! How a read of the API says whether an answer has changed, which every read does alike
//! (tournaments.feature), as `conditional.ts` says it for the TypeScript site: a mark of what it
//! said, the date it last changed, and nothing but a 304 where the app already has it.
//!
//! An answer is written here as JSON text, its fields in the order they are given, and not as a
//! `serde_json` value, which keeps an object's fields in the order of their names: a mark is made
//! of the words, and made of them in the TypeScript site's order it is the mark that site gives,
//! so that an app moved from one site to the other is not told everything has changed.

use axum::http::header::{
    CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::api::v1::read_as_node_does;
use crate::help_search::trimmed_as_javascript_does;

/// An object of JSON written with `fields` in the order given, each value already JSON.
#[must_use]
pub fn object(fields: &[(&str, String)]) -> String {
    let written: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{}:{value}", Value::from(*name)))
        .collect();
    format!("{{{}}}", written.join(","))
}

/// `text` as a JSON string.
#[must_use]
pub fn text(text: &str) -> String {
    Value::from(text).to_string()
}

/// What may be nothing, as JSON: `null` where it is.
#[must_use]
pub fn or_null(value: Option<String>) -> String {
    value.unwrap_or_else(|| "null".to_owned())
}

// What the answer says, as the answer is, so that two answers are the same where what they say
// is: a mark made from the words and nothing else about the request.
fn mark_of(said: &str) -> String {
    let digest = URL_SAFE_NO_PAD.encode(Sha256::digest(said.as_bytes()));
    format!("\"{}\"", &digest[..27])
}

/// A row with the mark of what it says added as `etag`, the same kind of mark an answer carries in
/// its header. It is made of the row alone, so that a row an app already has is told apart from
/// one that changed without the app comparing them field by field, whichever answer or page the
/// row came in.
#[must_use]
pub fn marked(fields: &[(&str, String)]) -> String {
    let row = object(fields);
    let mut with_mark = fields.to_vec();
    with_mark.push(("etag", text(&mark_of(&row))));
    object(&with_mark)
}

// Whether the app already has this answer, by the mark it sent. Every header of the name is read,
// one after the other, as Node joins them. A list goes by its mark alone; a read of one thing goes
// by the date it changed as well, where no mark is sent (`send_conditionally_by_date`).
fn already_has(headers: &HeaderMap, mark: &str) -> bool {
    let marks: Vec<String> = headers
        .get_all(IF_NONE_MATCH)
        .iter()
        .map(read_as_node_does)
        .collect();
    if marks.is_empty() {
        return false;
    }
    marks
        .join(", ")
        .split(',')
        .map(|each| {
            let each = trimmed_as_javascript_does(each);
            each.strip_prefix("W/").unwrap_or(each)
        })
        .any(|each| each == "*" || each == mark)
}

/// `said`, JSON, sent with its mark and the date it last changed, or only a 304 where the request
/// with `headers` shows the app has it. Kept by the app that asked and by nobody between, and not
/// used again before the app has asked whether it has changed, which is the whole of what an
/// unchanged answer costs.
#[must_use]
pub fn send_conditionally(
    headers: &HeaderMap,
    said: String,
    changed_at: Option<ReadOnlyDate>,
) -> Response {
    let mark = mark_of(&said);
    let mut answered = if already_has(headers, &mark) {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        ([(CONTENT_TYPE, "application/json; charset=utf-8")], said).into_response()
    };
    let sent = answered.headers_mut();
    sent.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    if let Ok(mark) = HeaderValue::from_str(&mark) {
        sent.insert(ETAG, mark);
    }
    if let Some(changed_at) = changed_at.and_then(http_date)
        && let Ok(date) = HeaderValue::from_str(&changed_at)
    {
        sent.insert(LAST_MODIFIED, date);
    }
    answered
}

/// As [`send_conditionally`], for a read of one thing, which goes by the date it changed as well as
/// by its mark: where the app sends no mark, an answer that has not changed since the date it sends
/// is answered not modified. Dates are said to the second, so a change within the second the app
/// was told of is not seen by comparing more finely than it was told. A mark, where one is sent,
/// decides alone, as the TypeScript site has it.
#[must_use]
pub fn send_conditionally_by_date(
    headers: &HeaderMap,
    said: String,
    changed_at: ReadOnlyDate,
) -> Response {
    let unchanged_since = headers.get(IF_NONE_MATCH).is_none()
        && headers
            .get(IF_MODIFIED_SINCE)
            .and_then(|since| since_of(&read_as_node_does(since)))
            .is_some_and(|since| changed_at.to_millis().div_euclid(1000) <= since.div_euclid(1000));
    let mut answered = send_conditionally(headers, said, Some(changed_at));
    if unchanged_since && answered.status() == StatusCode::OK {
        let kept = answered.headers().clone();
        answered = StatusCode::NOT_MODIFIED.into_response();
        answered.headers_mut().extend(kept);
        answered.headers_mut().remove(CONTENT_TYPE);
    }
    answered
}

// The moment an If-Modified-Since header says, in milliseconds, read as the HTTP date this site
// writes, or as a moment written out whole. Nothing where it is neither, which is never taken as
// unchanged.
fn since_of(written: &str) -> Option<i64> {
    let written = trimmed_as_javascript_does(written);
    jiff::fmt::rfc2822::parse(written)
        .map(|zoned| zoned.timestamp())
        .or_else(|_| written.parse::<jiff::Timestamp>())
        .ok()
        .map(jiff::Timestamp::as_millisecond)
}

// A moment as an HTTP header says one, which is how JavaScript's `toUTCString` writes it:
// `Sun, 01 Mar 2026 10:00:00 GMT`. Nothing for a moment further out than a date can be written.
fn http_date(moment: ReadOnlyDate) -> Option<String> {
    let timestamp = jiff::Timestamp::from_millisecond(moment.to_millis()).ok()?;
    Some(timestamp.strftime("%a, %d %b %Y %H:%M:%S GMT").to_string())
}
