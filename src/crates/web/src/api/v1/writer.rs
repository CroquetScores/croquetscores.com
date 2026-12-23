//! Who a request that changes something is for (writer.feature). Every route of the API that
//! changes something goes by this, so that the website's own pages and other people's software
//! call the same routes, and neither has a set of its own to keep as the other's changes.
//!
//! A request that sends a key is judged by the key alone, even where a session came with it. A
//! caller that sent one meant to be known by it, and a key that does not work mended by whoever
//! happened to be signed in would let a leaked or revoked key go on being tried with no one the
//! wiser.
//!
//! A browser on another website is refused whichever it sends, since a request that changes
//! something is refused when it came from somewhere else (`requests/cross_site.rs`). An app that is not a
//! browser page is not.
//!
//! What every such route does before it sends its own command, and how it answers once it has, is
//! here too ([`asked_to_change`], [`changed`], [`made`]), so that the routes that change a
//! tournament's people, its players, its teams and their players, and its competitions' players all
//! go through the same steps in the same order.
//!
//! A read whose answer is for whoever asks, as a tournament's notes and its scorers are listed to
//! its managers alone, is judged by the same rules but for writing ([`asked_to_read`],
//! [`read_for`]): any key that works may read, one made only to read among them, and a key made for
//! one tournament may read that one alone. A read of what a caller looks after, about no one
//! tournament, is answered for its account, and says which tournament a key was made for, so that
//! it tells of that one alone ([`asked_by_reader`]).

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use serde_json::Value;
use std::fmt;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::rate_limit::{Allowances, Asks, Caller, Counted};
use crate::api::v1::{admitted, refusal, with_headers};
use crate::readers::reader::reader_of;
use crate::requests::body::{BODY_LIMIT, said_in_up_to};
use crate::serving::errors::Failed;

/// The account, as its id is written, that a request from `caller` changes things for, the
/// reader signed in being in `extensions`. `tournament` is the id of the one the request is about,
/// where it is about one, which a key made for another tournament may not touch; a request about
/// none, as making a tournament is, is outside what a key made for one tournament may do.
///
/// # Errors
///
/// The answer to give in place of the route's: 401 where the key does not work or nothing was
/// sent to know the caller by, and 403 where the key may not make this change.
pub fn writer_of(
    caller: &Caller,
    extensions: &Extensions,
    tournament: Option<&str>,
) -> Result<String, Response> {
    account_of(caller, extensions, tournament, true)
}

// The account a request from `caller` is for, as `writer_of` says, where `writes` says whether it
// changes something, which a key made only to read may not.
fn account_of(
    caller: &Caller,
    extensions: &Extensions,
    tournament: Option<&str>,
    writes: bool,
) -> Result<String, Response> {
    if caller.carried_key {
        let Some(key) = &caller.key else {
            return Err(refuse_key(true));
        };
        if writes && !key.may_write {
            return Err(refusal(
                StatusCode::FORBIDDEN,
                "ApiKey.ReadOnly",
                "The API key was made only to read.",
                None,
            ));
        }
        if key
            .tournament
            .as_deref()
            .is_some_and(|limited_to| Some(limited_to) != tournament)
        {
            return Err(refusal(
                StatusCode::FORBIDDEN,
                "ApiKey.LimitedToAnotherTournament",
                "The API key was made for another tournament.",
                None,
            ));
        }
        return Ok(key.account.clone());
    }
    reader_of(extensions)
        .map(|reader| reader.value().to_owned())
        .ok_or_else(|| refuse_key(false))
}

/// The segments of a route's address that name what a change is about, the first of which is
/// always the part of the tournament's id after `tournament/`, since every change these routes take
/// is to a tournament.
pub trait AboutATournament {
    /// The part of the tournament's id after `tournament/`.
    fn tournament(&self) -> &str;
}

impl AboutATournament for String {
    fn tournament(&self) -> &str {
        self
    }
}

impl AboutATournament for (String, String) {
    fn tournament(&self) -> &str {
        &self.0
    }
}

impl AboutATournament for (String, String, String) {
    fn tournament(&self) -> &str {
        &self.0
    }
}

/// What a route that changes a tournament has found before it sends its own command.
///
/// Its `Debug` writes out whose change it is and to which tournament, and leaves out the body,
/// which is whatever the caller sent.
pub struct Asked<T> {
    /// Whose change it is, as the account's id is written.
    pub writer: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The segments of the address, as they were read.
    pub segments: T,
    /// The body; nothing where none was sent.
    pub said: Value,
    /// What the count says of the allowance, which every answer carries.
    pub headers: HeaderMap,
}

impl<T> fmt::Debug for Asked<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Asked")
            .field("writer", &self.writer)
            .field("tournament", &self.tournament)
            .finish_non_exhaustive()
    }
}

/// A request to change the tournament its address names, made ready to be sent: the request
/// counted and its ids each found one segment, then its body read, even where the route reads
/// nothing of it, then whose it is. An address whose segments could not be read is answered as
/// axum answers one, after it is counted, as every request is.
///
/// # Errors
///
/// The answer to give in place of the route's, which carries what the count says of the allowance
/// wherever the count let the request through.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_to_change<T: AboutATournament>(
    mediator: &Mediator,
    allowances: &Allowances,
    segments: Result<Path<T>, PathRejection>,
    request: Request,
) -> Result<Asked<T>, Response> {
    asked_to_change_up_to(mediator, allowances, segments, request, BODY_LIMIT).await
}

/// As [`asked_to_change`], for a route whose body may hold up to `limit` bytes rather than the
/// API's own limit.
///
/// # Errors
///
/// As [`asked_to_change`].
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_to_change_up_to<T: AboutATournament>(
    mediator: &Mediator,
    allowances: &Allowances,
    segments: Result<Path<T>, PathRejection>,
    request: Request,
    limit: usize,
) -> Result<Asked<T>, Response> {
    let (mut parts, body) = request.into_parts();
    let Counted { caller, headers } =
        admitted(mediator, allowances, &mut parts, Asks::Change).await?;
    let segments = match segments {
        Ok(Path(segments)) => segments,
        Err(rejection) => return Err(with_headers(rejection.into_response(), &headers)),
    };
    let said = match said_in_up_to(&parts.headers, body, limit).await {
        Ok(said) => said,
        Err(refused) => return Err(with_headers(refused.into_response(), &headers)),
    };
    let tournament = format!("tournament/{}", segments.tournament());
    let writer = writer_of(&caller, &parts.extensions, Some(&tournament))
        .map_err(|refused| with_headers(refused, &headers))?;
    Ok(Asked {
        writer,
        tournament,
        segments,
        said,
        headers,
    })
}

/// What a request to make something that is about no tournament yet has found before it sends its
/// own command, as creating a tournament is.
///
/// Its `Debug` writes out whose change it is, and leaves out the body, which is whatever the caller
/// sent.
pub struct AskedToCreate {
    /// Whose change it is, as the account's id is written.
    pub writer: String,
    /// The body; nothing where none was sent.
    pub said: Value,
    /// What the count says of the allowance, which every answer carries.
    pub headers: HeaderMap,
}

impl fmt::Debug for AskedToCreate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AskedToCreate")
            .field("writer", &self.writer)
            .finish_non_exhaustive()
    }
}

/// A request to make something about no tournament, made ready to be sent, as
/// [`asked_to_change`] makes one about a tournament ready: counted, its body read, then whose it
/// is. A key made for one tournament may not make another (`writer_of`).
///
/// # Errors
///
/// As [`asked_to_change`].
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_to_create(
    mediator: &Mediator,
    allowances: &Allowances,
    request: Request,
) -> Result<AskedToCreate, Response> {
    let (mut parts, body) = request.into_parts();
    let Counted { caller, headers } =
        admitted(mediator, allowances, &mut parts, Asks::Change).await?;
    let said = match said_in_up_to(&parts.headers, body, BODY_LIMIT).await {
        Ok(said) => said,
        Err(refused) => return Err(with_headers(refused.into_response(), &headers)),
    };
    let writer = writer_of(&caller, &parts.extensions, None)
        .map_err(|refused| with_headers(refused, &headers))?;
    Ok(AskedToCreate {
        writer,
        said,
        headers,
    })
}

/// What a route that reads something of a tournament for whoever asks has found before it asks the
/// application.
#[derive(Debug)]
pub struct AskedToRead<T> {
    /// Who is reading, as the account's id is written.
    pub reader: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The segments of the address, as they were read.
    pub segments: T,
    /// What the count says of the allowance, which every answer carries.
    pub headers: HeaderMap,
}

/// A request to read what the tournament its address names tells only whoever asks, made ready to
/// be asked, as [`asked_to_change`] makes a change ready: counted as what only managers read, which
/// a reader signed in with no key is not counted for, as the admin asked `/api/site` for it uncounted
/// before; its ids each found one segment; then whose it is, by the key sent alone where one is, or
/// else the reader signed in.
///
/// # Errors
///
/// The answer to give in place of the route's, as [`asked_to_change`] gives one, but that a key
/// made only to read is let through.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_to_read<T: AboutATournament>(
    mediator: &Mediator,
    allowances: &Allowances,
    segments: Result<Path<T>, PathRejection>,
    request: Request,
) -> Result<AskedToRead<T>, Response> {
    asked_to_read_as(mediator, allowances, segments, request, Asks::Managed).await
}

/// As [`asked_to_read`], counted as `asks` says: as a list a form chooses from where the answer is
/// the website's and not the tournament's, as the names its competitions go by are.
///
/// # Errors
///
/// As [`asked_to_read`].
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_to_read_as<T: AboutATournament>(
    mediator: &Mediator,
    allowances: &Allowances,
    segments: Result<Path<T>, PathRejection>,
    request: Request,
    asks: Asks,
) -> Result<AskedToRead<T>, Response> {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } = admitted(mediator, allowances, &mut parts, asks).await?;
    let segments = match segments {
        Ok(Path(segments)) => segments,
        Err(rejection) => return Err(with_headers(rejection.into_response(), &headers)),
    };
    let tournament = format!("tournament/{}", segments.tournament());
    let reader = account_of(&caller, &parts.extensions, Some(&tournament), false)
        .map_err(|refused| with_headers(refused, &headers))?;
    Ok(AskedToRead {
        reader,
        tournament,
        segments,
        headers,
    })
}

/// What a read of what its caller looks after, about no one tournament, has found before it asks
/// the application.
#[derive(Debug)]
pub struct AskedByReader {
    /// Who is reading, as the account's id is written.
    pub reader: String,
    /// The tournament a key sent was made for, as its id is written, which is all it may be told
    /// of; nothing where the key was made for none, or the reader is signed in.
    pub limited_to: Option<String>,
    /// What the request was, its body aside, for the website it is to and what its address asks.
    pub parts: Parts,
    /// What the count says of the allowance, which every answer carries.
    pub headers: HeaderMap,
}

/// A request to read what its caller looks after, about no one tournament, made ready to be asked,
/// counted as `asks` says: whose it is, by the key sent alone where one is, a key made only to read
/// among them, or else the reader signed in. A key made for one tournament is let through, and
/// what it is told is for the route to keep to that tournament.
///
/// # Errors
///
/// The answer to give in place of the route's: as counting does, 401 where the key does not work or
/// nothing was sent to know the caller by.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn asked_by_reader(
    mediator: &Mediator,
    allowances: &Allowances,
    request: Request,
    asks: Asks,
) -> Result<AskedByReader, Response> {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } = admitted(mediator, allowances, &mut parts, asks).await?;
    let limited_to = caller.key.as_ref().and_then(|key| key.tournament.clone());
    // Asked as for the tournament the key was made for, so that such a key is not refused for
    // asking about none: what it is told is kept to that one by the route.
    let reader = account_of(&caller, &parts.extensions, limited_to.as_deref(), false)
        .map_err(|refused| with_headers(refused, &headers))?;
    Ok(AskedByReader {
        reader,
        limited_to,
        parts,
        headers,
    })
}

/// The answer to a read for whoever asked: what it says, written as JSON, to them and to nobody
/// else, so it is neither kept nor shared, and a cache in between is told the answer differs with
/// the key and the session; what the tournament refused is answered as the API answers any
/// refusal.
#[must_use]
pub fn read_for(read: Result<String, Failure>, headers: &HeaderMap) -> Response {
    let answer = match read {
        Ok(said) => (
            [
                (CACHE_CONTROL, "no-store"),
                (VARY, "Authorization, Cookie"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            said,
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, headers)
}

/// The answer to a change: nothing to say where it was made, and kept by nobody; what the
/// tournament refused is answered as the API answers any refusal.
#[must_use]
pub fn changed(sent: Result<(), Failure>, headers: &HeaderMap) -> Response {
    let answer = match sent {
        Ok(()) => (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, headers)
}

/// The answer to a change that made something: its id, as `{"id": "…"}`, and kept by nobody; what
/// the tournament refused is answered as the API answers any refusal.
#[must_use]
pub fn made(sent: Result<String, Failure>, headers: &HeaderMap) -> Response {
    let answer = match sent {
        Ok(id) => (
            StatusCode::CREATED,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            serde_json::json!({ "id": id }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, headers)
}
