//! Who a request that changes something is for (writer.feature), as `writer.ts` finds it for the
//! TypeScript site. Every route of the API that changes something goes by this, so that the
//! website's own pages and other people's software call the same routes, and neither has a set of
//! its own to keep as the other's changes.
//!
//! A request that sends a key is judged by the key alone, even where a session came with it. A
//! caller that sent one meant to be known by it, and a key that does not work mended by whoever
//! happened to be signed in would let a leaked or revoked key go on being tried with no one the
//! wiser.
//!
//! A browser on another website is refused whichever it sends, since a request that changes
//! something is refused when it came from somewhere else (cross_site.rs). An app that is not a
//! browser page is not.

use axum::http::{Extensions, StatusCode};
use axum::response::Response;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::rate_limit::Caller;
use crate::api::v1::refusal;
use crate::reader::reader_of;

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
    if caller.carried_key {
        let Some(key) = &caller.key else {
            return Err(refuse_key(true));
        };
        if !key.may_write {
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
