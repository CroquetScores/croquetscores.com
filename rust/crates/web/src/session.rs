//! How a reader stays signed in between one page and the next, as `session.ts` keeps them for the
//! TypeScript site.
//!
//! Signing in starts a session: a cookie holding an id that means nothing by itself, and a row kept
//! against the account with a hash of that id (the hashing and the keeping are the session
//! store's). The cookie is HttpOnly, Secure and SameSite=Lax, for the reasons the theme's cookie
//! is, and is given the session's own 90 days each time it is set, so that it outlives closing the
//! browser and goes when the session does.
//!
//! Every signing in starts a new session with a new id, and carries on nothing the browser already
//! held: an id planted in a reader's browser before they signed in would otherwise be shared with
//! whoever planted it.
//!
//! So far only starting one, which signing in does (signIn.feature). Reading one back as a request
//! arrives, and signing out, come with session.feature.

use axum::http::HeaderMap;
use croquetscores_application::failure::Failure;
use croquetscores_application::sessions::Sessions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::cookies::cookie_of;
use crate::public::theme::KEPT_BY_THE_SERVER;

/// The name of the cookie a session's id is kept in.
pub const SESSION_COOKIE: &str = "session";

/// How long a session lasts from its last use, in seconds, which its cookie is given too.
const LASTS_SECONDS: u64 = 90 * 24 * 60 * 60;

/// Starts a session for `account` at `at`, in `sessions`, and answers with the cookie that keeps
/// it, as a `Set-Cookie` header's value. The browser is given a new id whatever it held: nothing of
/// an earlier session is carried on.
///
/// # Errors
///
/// Whatever the sessions failed with.
pub async fn start_session(
    sessions: &dyn Sessions,
    headers: &HeaderMap,
    account: &AccountId,
    at: ReadOnlyDate,
) -> Result<String, Failure> {
    // The one the browser held is ended first, so that a copy of it, or an id planted before
    // signing in, is worth nothing once the reader has signed in.
    if let Some(held) = cookie_of(headers, SESSION_COOKIE).filter(|held| !held.is_empty()) {
        sessions.end(&held).await?;
    }
    let id = sessions.start(account, at).await?;
    Ok(format!(
        "{SESSION_COOKIE}={id}; Max-Age={LASTS_SECONDS}; {KEPT_BY_THE_SERVER}"
    ))
}
