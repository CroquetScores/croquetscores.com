//! How an app says which key it is, as `apiKey.ts` reads it for the TypeScript site: the key sent
//! with each request, as a bearer token in the Authorization header, which is where a program is
//! expected to put one and where nothing logs it as it logs an address. Never in the address,
//! which proxies, browsers and logs all keep.
//!
//! What is answered to a key that is missing and to one that does not work differs, since an app
//! can mend the first by sending one and can only be told of the second; and it says no more of
//! why a key does not work, since which of the reasons it was is what must not be told
//! (`identify_api_key.feature`).

use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, WWW_AUTHENTICATE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::api::v1::read_as_node_does;
use crate::help_search::is_javascript_space;

/// The key `headers` carry, or nothing where they carry none: `Bearer`, in any case, one space or
/// more, the key, and nothing after it but space, as the TypeScript site's pattern reads it.
#[must_use]
pub fn key_of(headers: &HeaderMap) -> Option<String> {
    let header = read_as_node_does(headers.get(AUTHORIZATION)?);
    let scheme = header.get(..6)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let rest = &header[6..];
    let key = rest.strip_prefix(' ')?.trim_start_matches(' ');
    let key = key.trim_end_matches(is_javascript_space);
    (!key.is_empty() && !key.contains(is_javascript_space)).then(|| key.to_owned())
}

/// The answer to a request that carries no key that works, `carried` saying whether it carried
/// one at all, in the shape of the API's errors: a stable code apps rely on, and a sentence for
/// whoever reads a log.
#[must_use]
pub fn refuse_key(carried: bool) -> Response {
    let said = if carried {
        json!({ "code": "ApiKey.Invalid", "message": "The API key does not work." })
    } else {
        json!({
            "code": "ApiKey.Missing",
            "message": "Send an API key as Authorization: Bearer followed by the key.",
        })
    };
    (
        StatusCode::UNAUTHORIZED,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
            (WWW_AUTHENTICATE, r#"Bearer realm="Croquet Scores API""#),
        ],
        said.to_string(),
    )
        .into_response()
}
