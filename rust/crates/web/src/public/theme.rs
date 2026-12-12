//! Where the theme choice in the footer posts, as `theme.ts` is for the TypeScript site. It
//! records a preference and sends the reader back where they were, which is what makes the choice
//! work with no scripting (theme.feature). Which theme a page is drawn in is read from the cookie
//! this keeps, by the layer in the site's theme.rs.

use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::Value;

use crate::errors::Failed;
use crate::request_body::said_in;
use crate::theme::{THEME_COOKIE, THEMES, Theme, safe_return_path};

/// Where the choice is posted.
pub const THEME_PATH: &str = "/theme";

/// How long a choice is kept: a year, in seconds.
pub(crate) const A_YEAR: u64 = 60 * 60 * 24 * 365;

/// How every cookie this site keeps for a reader is set: out of reach of a script on the page,
/// never sent in the clear, and for this site alone. Secure always, rather than worked out from
/// the request: behind whatever ends HTTPS in front of the site, the connection that reaches it
/// is plain HTTP, so a cookie set by what the request says would never be Secure where it most
/// needs to be, and reading X-Forwarded-Proto instead would trust a header any client can send.
/// Browsers treat localhost as secure, so development over plain HTTP loses nothing. Written in
/// the order the TypeScript site's cookies are.
pub(crate) const KEPT_BY_THE_SERVER: &str = "Path=/; HttpOnly; Secure; SameSite=Lax";

/// The router given, with the choice of theme on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_theme_route<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(THEME_PATH, post(choose))
}

async fn choose(headers: HeaderMap, body: Body) -> Result<Response, Failed> {
    let said = said_in(&headers, body).await?;
    let Some(theme) = said
        .get("theme")
        .and_then(Value::as_str)
        .and_then(|name| THEMES.into_iter().find(|theme| theme.name() == name))
    else {
        return Ok(unrecognised("Theme.Unrecognised"));
    };
    // Choosing System is choosing not to have chosen, so the cookie goes rather than recording
    // the absence of a preference. It goes with the same attributes it was kept with, written
    // with the date that has gone between the path and the rest, where the TypeScript site's
    // clearing writes it, rather than with KEPT_BY_THE_SERVER whole.
    let cookie = match theme {
        Theme::System => format!(
            "{THEME_COOKIE}=; Max-Age=0; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT; \
             HttpOnly; Secure; SameSite=Lax"
        ),
        chosen => format!(
            "{THEME_COOKIE}={}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
            chosen.name()
        ),
    };
    Ok(sent_back(&said, &cookie))
}

/// What a choice that names nothing offered is answered with, `code` saying which choice it was.
pub(crate) fn unrecognised(code: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "error": code }).to_string(),
    )
        .into_response()
}

/// The reader sent back to where the form `said` they were, with `cookie` kept. A 303, so the
/// browser follows with a GET and the back button does not offer to post the form again.
///
/// # Panics
///
/// Never in practice: only where the origin a return is resolved against is not a URL, which it is,
/// or where the cookie is not a header's value, and a cookie is made of names the site chose.
pub(crate) fn sent_back(said: &Value, cookie: &str) -> Response {
    sent_back_keeping(said, Some(cookie))
}

/// The same, with `cookie` kept where there is one to keep.
///
/// # Panics
///
/// Never in practice: only where the origin a return is resolved against is not a URL, which it is,
/// or where the cookie is not a header's value, and a cookie is made of names the site chose.
pub(crate) fn sent_back_keeping(said: &Value, cookie: Option<&str>) -> Response {
    let back = safe_return_path(said.get("return").and_then(Value::as_str));
    // Resolved as a browser resolves an address, which escapes whatever a header cannot hold, so
    // the home page is only a guard against what cannot happen.
    let back = HeaderValue::from_str(&back).unwrap_or(HeaderValue::from_static("/"));
    let mut response = (StatusCode::SEE_OTHER, [(LOCATION, back)]).into_response();
    if let Some(cookie) = cookie {
        let cookie = HeaderValue::from_str(cookie)
            .expect("A cookie is made of names the site chose, which a header can hold.");
        response.headers_mut().insert(SET_COOKIE, cookie);
    }
    response
}
