//! How a reader stays signed in between one page and the next.
//!
//! Signing in starts a session: a cookie holding an id that means nothing by itself, and a row kept
//! against the account with a hash of that id (the hashing and the keeping are the session
//! store's). The cookie is `HttpOnly`, Secure and SameSite=Lax, for the reasons the theme's cookie
//! is, and is given the session's own 90 days each time it is set, so that it outlives closing the
//! browser and goes when the session does.
//!
//! Every signing in starts a new session with a new id, and carries on nothing the browser already
//! held: an id planted in a reader's browser before they signed in would otherwise be shared with
//! whoever planted it.
//!
//! Signing out ends the session of the browser it is asked from and no other, and its row is
//! deleted, so a copy of the cookie taken beforehand stops working too. It is asked for by a form
//! posted to /account/sign-out rather than by a link, so that another site cannot sign a reader out
//! by putting the link in an image.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::extract::Request;
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::signing_in::signed_in_account::SignedInAccount;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::page::account_menu::SIGN_OUT_PATH;
use crate::public::site_pages::theme::KEPT_BY_THE_SERVER;
use crate::readers::cookies::cookie_of;
use crate::readers::reader::{Reader, SignedInReader};
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::ASSETS_PATH;
use crate::serving::errors::Failed;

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
    Ok(kept(&id))
}

/// The cookie taken away, with the path it was kept with and the date that has gone.
pub const SESSION_GONE: &str = "session=; Max-Age=0; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT";

/// Ends the session the request with `headers` came with, if it came with one, in `sessions`. The
/// cookie is the caller's to take away, with [`SESSION_GONE`].
///
/// # Errors
///
/// Whatever the sessions failed with.
pub async fn end_session(sessions: &dyn Sessions, headers: &HeaderMap) -> Result<(), Failure> {
    match cookie_of(headers, SESSION_COOKIE).filter(|held| !held.is_empty()) {
        Some(held) => sessions.end(&held).await,
        None => Ok(()),
    }
}

// The cookie that keeps the session `id`, for its whole 90 days.
fn kept(id: &str) -> String {
    format!("{SESSION_COOKIE}={id}; Max-Age={LASTS_SECONDS}; {KEPT_BY_THE_SERVER}")
}

/// Whoever the session cookie of a request signs in, if anybody.
///
/// A request carrying no session costs nothing: there is nothing to look up, so no connection is
/// taken and no transaction begun. One that does is looked up in a transaction of its own, as
/// every other read is.
///
/// A session found is given its 90 days again, in the table and in the cookie alike, so that a
/// reader who keeps coming back is never asked to sign in again. The cookie has to be set afresh
/// for that: a browser counts a cookie's life from when it was given it, and would otherwise drop
/// it 90 days after signing in however often its reader came back.
///
/// Whether the account has a password, and whether it is an administrator, are asked only once a
/// session has been found, and so only for a reader who is signed in. Both are asked on every
/// request rather than kept with the session, so that a role taken away is gone from the next page,
/// and so are asked of a read model and not of the account's profile, which reads every event the
/// account has (`signed_in_account.feature`).
///
/// A request for one of the site's own files is not asked at all. Nothing under /assets/ is drawn
/// for a reader, so there is nothing there to know, and the answer is sent as public and kept for
/// a year, so renewing the cookie on it would hang a reader's session id on a reply that a cache
/// between the site and its readers is invited to hand to somebody else.
///
/// Its `Debug` writes out its name alone, since what it holds are the ports it asks and the
/// mediator.
pub struct ReaderFromSessions {
    /// Where the sessions are kept.
    pub sessions: Arc<dyn Sessions>,
    /// Where a session is looked up, in a transaction of its own.
    pub transactions: Arc<dyn Transactions>,
    /// What answers for the account the session is of.
    pub mediator: Arc<Mediator>,
}

impl fmt::Debug for ReaderFromSessions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ReaderFromSessions")
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl Reader for ReaderFromSessions {
    /// The account the request's session cookie is of, where it is one the site keeps.
    ///
    /// # Panics
    ///
    /// Where the mediator does, as `Mediator::query` says.
    async fn reader_of(
        &self,
        asked: &Parts,
        said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        if asked.uri.path().starts_with(ASSETS_PATH) {
            return Ok(None);
        }
        let Some(id) = cookie_of(&asked.headers, SESSION_COOKIE).filter(|id| !id.is_empty()) else {
            return Ok(None);
        };
        let at = asked
            .extensions
            .get::<RequestedAt>()
            .ok_or("A reader was asked of a request never stamped with the moment it arrived.")?
            .moment();
        let sessions = &self.sessions;
        let mut found = None;
        self.transactions
            .in_transaction(Box::pin(async {
                found = sessions.reader_of(&id, at).await?;
                Ok(())
            }))
            .await?;
        let Some(account) = found else {
            return Ok(None);
        };
        said_back.append(SET_COOKIE, HeaderValue::from_str(&kept(&id))?);
        let signed_in = self
            .mediator
            .query(SignedInAccount {
                account: account.value().to_owned(),
            })
            .await?;
        Ok(Some(SignedInReader {
            account,
            has_password: signed_in.is_some_and(|account| account.has_password),
            is_administrator: signed_in.is_some_and(|account| account.is_administrator),
        }))
    }
}

/// The router given, with signing out on it: the session the request came with ended in
/// `sessions`, in a transaction begun by `transactions`, its cookie taken away, and the reader sent
/// to the home page.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_sign_out<S>(
    router: Router<S>,
    sessions: Arc<dyn Sessions>,
    transactions: Arc<dyn Transactions>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        SIGN_OUT_PATH,
        post(move |request: Request| async move {
            let headers = request.headers();
            transactions
                .in_transaction(Box::pin(end_session(sessions.as_ref(), headers)))
                .await
                .map_err(Failed)?;
            Ok::<_, Failed>(
                (
                    StatusCode::SEE_OTHER,
                    [
                        (LOCATION, HeaderValue::from_static("/")),
                        (SET_COOKIE, HeaderValue::from_static(SESSION_GONE)),
                    ],
                )
                    .into_response(),
            )
        }),
    )
}
