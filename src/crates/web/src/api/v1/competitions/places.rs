//! A place in an order, as an address names it with `?place=`, the first being 1: read the same
//! wherever something is put straight into a place, a competition's player or bye
//! (`competition_player_actions.rs`), a tournament's player (`tournament_player_actions.rs`) or a
//! competition (`competition_actions.rs`), so that one an app is refused for in one is refused in
//! every other.

use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use url::form_urlencoded;

use crate::api::v1::{refusal, with_headers};

/// Every value the query gives `field`, as written, decoded as a query is. Nothing where it names
/// none.
pub(crate) fn named_in(query: &str, field: &str) -> Vec<String> {
    form_urlencoded::parse(query.as_bytes())
        .filter(|(name, _)| name == field)
        .map(|(_, value)| value.into_owned())
        .collect()
}

/// The place `places` names: nothing where none is given, and refused where what is given is
/// anything but one whole number from 1 written in digits alone. Read strictly, since a word or a
/// fraction taken for some other place would put something where nobody asked, and a place given
/// twice is a list, which no place is. A place of 0 is no place, since the first is 1, so it is
/// refused with the rest rather than left for whatever is ordered to find it has no such place.
pub(crate) fn place_of(places: &[String]) -> Result<Option<i64>, ()> {
    match places {
        [] => Ok(None),
        [place] if !place.is_empty() && place.bytes().all(|byte| byte.is_ascii_digit()) => place
            .parse::<i64>()
            .ok()
            .filter(|place| *place >= 1)
            .map(Some)
            .ok_or(()),
        _ => Err(()),
    }
}

/// The places the query of the address `uri` names, as `named_in` reads them.
pub(crate) fn places_in(uri: &axum::http::Uri) -> Vec<String> {
    uri.query().map_or_default(|query| named_in(query, "place"))
}

/// The request refused as invalid for what `field` says, with the headers its answer carries.
pub(crate) fn invalid(message: &str, field: &str, headers: &HeaderMap) -> Response {
    with_headers(
        refusal(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Request.Invalid",
            message,
            Some(field),
        ),
        headers,
    )
}
