//! Who the reader of a request is (reader.feature), which the account menu asks so that it can
//! offer the ways in or the account's own pages, and which every page that is somebody's own
//! asks before it shows anything.
//!
//! The way of telling is given to the site rather than found here. In life it reads the session
//! cookie; a scenario that has no database to keep sessions in hands in one of its own, and says
//! with it that a reader is signed in without anybody having signed in.
//!
//! It is asked once, as a request arrives, so that a page asking twice asks the database once.
//! The TypeScript site does that with a decoration of Fastify's request and a hook as the
//! request arrives; here it is a layer over the router, which keeps what it was told in the
//! request's extensions, where a route reads it through the functions below. A layer rather
//! than an extractor each route calls, since an extractor is run again by every route that asks,
//! and the account menu and the page it is on would each read the session.
//!
//! Like `security_headers.rs`, the layer covers only the routes and the fallback already on the
//! router when it is laid, so it is laid over the router once its pages are on it.

use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::extract::Request;
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_application::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_application::failure::Failure;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;

/// The account a reader is signed in to, whether it has a password, and whether it holds the
/// Administrator role. The account menu asks the second on every page, since what it offers a
/// reader whose account has none leaves out every page that asks for one; the administrator's
/// pages ask the third.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedInReader {
    /// The account the reader is signed in to.
    pub account: AccountId,
    /// Whether that account has a password.
    pub has_password: bool,
    /// Whether that account holds the Administrator role.
    pub is_administrator: bool,
}

/// What says which account the reader of a request is signed in to, if any.
#[async_trait]
pub trait Reader: Send + Sync + 'static {
    /// The reader of the request `asked`, or nothing where nobody is signed in. It is handed
    /// `said_back` as well, the headers sent back with the answer, because reading a session is
    /// using one: what says so may want to say it back to the browser.
    ///
    /// # Errors
    ///
    /// Whatever stopped it finding out, `Database.Unreachable` among them. The request is then
    /// answered with the failure rather than shown.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn reader_of(
        &self,
        asked: &Parts,
        said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure>;
}

/// Nobody is signed in, which is so wherever there is nothing to tell by.
#[derive(Debug, Clone, Copy, Default)]
pub struct NobodySignedIn;

#[async_trait]
impl Reader for NobodySignedIn {
    async fn reader_of(
        &self,
        _asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        Ok(None)
    }
}

/// What a request's extensions, and its answer's, keep of what the way of telling said. A request it was never
/// laid over has none, and is read as the TypeScript site reads an undecorated one: nobody, and
/// known to be nobody.
#[derive(Debug, Clone, Default)]
struct Told {
    reader: Option<SignedInReader>,
    unknown: bool,
}

/// What a request the way of telling failed for is answered with, in the answer's extensions:
/// what failed, for whatever answers failures to say what it makes of it. Shared, since an
/// extension has to be cloneable and a failure is not.
#[derive(Debug, Clone)]
pub struct ReaderNotFound(pub Arc<Failure>);

/// The router given, with every request it answers saying who its reader is, as `reader`
/// decides. A route, a fallback or a router merged or nested after this is not covered, so it is
/// called once the pages are on the router.
pub fn know_the_reader<S>(router: Router<S>, reader: Arc<dyn Reader>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(move |request: Request, next: Next| {
        let reader = Arc::clone(&reader);
        async move { told_by(reader.as_ref(), request, next).await }
    }))
}

async fn told_by(reader: &dyn Reader, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    let mut said_back = HeaderMap::new();
    let found = reader.reader_of(&parts, &mut said_back).await;
    let mut response = match found {
        Ok(reader) => {
            let told = Told {
                reader,
                unknown: false,
            };
            parts.extensions.insert(told.clone());
            let mut response = next.run(Request::from_parts(parts, body)).await;
            // Kept on the answer as well, since whatever is laid outside this layer, such as
            // what answers a failure with a page and its account menu, sees the answer and not
            // the request this layer handed on. Fastify's error handler is handed the request,
            // which is why the TypeScript site needs no such thing.
            response.extensions_mut().insert(told);
            response
        }
        Err(failure) => not_found(failure),
    };
    // Added to what the page said rather than in place of it, since both may set a cookie: a
    // renewed session's beside a page's own, such as signing out or choosing a theme. What was said
    // here goes first, as Fastify sends what a hook set before what the handler set, so that where
    // both set the same cookie the page's, read last by the browser, is the one kept: signing out
    // takes away the cookie the session was just renewed in. Sent with a failure too, as Fastify
    // sends what a hook said before it threw.
    let page_said = std::mem::take(response.headers_mut());
    let headers = response.headers_mut();
    for said in [said_back, page_said] {
        let mut name = None;
        for (named, value) in said {
            // A name is given only with the first of its values, and the rest are under it.
            if named.is_some() {
                name = named;
            }
            if let Some(name) = &name {
                headers.append(name.clone(), value);
            }
        }
    }
    response
}

/// The answer to a request whose reader could not be found out: not the page, but the failure,
/// for whatever answers failures to answer as it would be anywhere else. A layer has to answer
/// with something, where Fastify's hook throws and leaves the answer to its error handler.
fn not_found(failure: Failure) -> Response {
    // Sessions are in the database, so a database that cannot be reached leaves the site not
    // knowing who is asking, which is not the same as nobody. What answers the failure has only
    // the answer to go by, since the request's extensions go no further out than this layer, so
    // it is kept there, and the answer must not say either way.
    let unknown = failure
        .downcast_ref::<Refused>()
        .is_some_and(|refused| refused.code() == DATABASE_UNREACHABLE);
    let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();
    let extensions = response.extensions_mut();
    extensions.insert(Told {
        reader: None,
        unknown,
    });
    extensions.insert(ReaderNotFound(Arc::new(failure)));
    response
}

fn told(extensions: &Extensions) -> Told {
    extensions.get::<Told>().cloned().unwrap_or_default()
}

/// The account the reader of the request with `extensions` is signed in to, or nothing.
#[must_use]
pub fn reader_of(extensions: &Extensions) -> Option<AccountId> {
    told(extensions).reader.map(|reader| reader.account)
}

/// Whether the account the reader of the request with `extensions` is signed in to has a
/// password. Nobody signed in has none.
#[must_use]
pub fn has_password(extensions: &Extensions) -> bool {
    told(extensions)
        .reader
        .is_some_and(|reader| reader.has_password)
}

/// Whether the account the reader of the request with `extensions` is signed in to holds the
/// Administrator role. Nobody signed in holds none.
#[must_use]
pub fn is_administrator(extensions: &Extensions) -> bool {
    told(extensions)
        .reader
        .is_some_and(|reader| reader.is_administrator)
}

/// Whether the site found out who is asking. False only where it tried and the database could
/// not be reached; a request with no session is a reader known to be nobody.
#[must_use]
pub fn reader_known(extensions: &Extensions) -> bool {
    !told(extensions).unknown
}

/// Whether the reader of the request with `extensions` is signed in to anything.
#[must_use]
pub fn signed_in(extensions: &Extensions) -> bool {
    told(extensions).reader.is_some()
}
