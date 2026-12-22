//! The tournaments a reader's device has visited lately, which the home page lists
//! (`visited_tournaments.feature`). Each is kept by its address, as "2026/ac/spring-open", and not
//! by its name, so that what the page says is what the tournament is called now, and a tournament
//! since archived is left out rather than shown stale. It is kept in a cookie for the reason the
//! sorting and the filter are (`remembered_sorting.rs`): the server draws the home page before
//! any script could read it.
//!
//! Unlike the filter it is remembered from any request that opens a tournament's page, however the
//! reader came to it, since a link followed from an email is a tournament visited all the same.
//! What it changes is a list of links to public pages, which nobody is deceived by, and the cookie
//! holds nothing of who the reader is.
//!
//! It is written, as a query of `tournament` fields, so that a device that visited a tournament
//! on one site finds it listed on the other.

use axum::http::HeaderMap;
use url::form_urlencoded;

use crate::readers::cookies::decoded_cookie_of;
use crate::readers::remembered_sorting::{forgotten, kept_for_a_year};

/// The name of the cookie the tournaments visited are kept in.
pub const VISITED_COOKIE: &str = "visited";

/// How many tournaments are remembered. A sixth pushes the oldest out.
pub const MOST_VISITED: usize = 5;

// What each address is kept under in the cookie.
const FIELD: &str = "tournament";

/// The addresses the device whose request carried `headers` remembers, the one visited latest
/// first. A cookie nobody can make sense of remembers nothing, however it came to be: a reader's
/// device is theirs to do what they like with. Each is read once, and never more than are kept,
/// whatever the cookie says, since it is read on the way in and so is not to be trusted to be as
/// it was written.
#[must_use]
pub fn visited_of(headers: &HeaderMap) -> Vec<String> {
    let Some(written) = decoded_cookie_of(headers, VISITED_COOKIE) else {
        return Vec::new();
    };
    let mut visited: Vec<String> = Vec::new();
    for (field, address) in form_urlencoded::parse(written.as_bytes()) {
        if field == FIELD && !address.is_empty() && !visited.iter().any(|one| *one == address) {
            visited.push(address.into_owned());
        }
    }
    visited.truncate(MOST_VISITED);
    visited
}

/// The cookie that remembers that the device whose request carried `headers` visited the
/// tournament at `address`: it is put first, taken out of wherever else it was, and the one visited
/// longest ago is dropped where there are now more than are kept.
///
/// It is sent on every visit, even when the list comes out as it was. A browser counts a cookie's
/// life from when it was given it, so sending it again is what keeps a reader who comes back every
/// week from losing their list a year after the first visit, as the session's cookie is.
#[must_use]
pub fn visit_remembered(headers: &HeaderMap, address: &str) -> String {
    let mut now = vec![address.to_owned()];
    now.extend(
        visited_of(headers)
            .into_iter()
            .filter(|each| each != address),
    );
    now.truncate(MOST_VISITED);
    cookie_of(&now)
}

/// The cookie that remembers what the device whose request carried `headers` remembers, without
/// the tournament at `address` (`visited_tournaments.feature`), the others in the order they were
/// in. Nothing is put in its place: only five were kept, so one pushed out before is not known.
///
/// An address not remembered changes nothing, and is not refused: the list is the reader's own,
/// and there is nothing in it to protect from them. The cookie is sent all the same, for the
/// reason a visit sends it.
#[must_use]
pub fn visit_forgotten(headers: &HeaderMap, address: &str) -> String {
    let now: Vec<String> = visited_of(headers)
        .into_iter()
        .filter(|each| each != address)
        .collect();
    cookie_of(&now)
}

// The cookie that remembers `now`, in that order. Where there is nothing to remember it is
// forgotten rather than kept empty, so that a device that has removed all it visited is the same
// as one that has visited nothing. That leaves aside the addresses of tournaments since archived
// or gone, which the cookie still holds though the list does not show them: they are kept, since
// telling them apart would mean asking the database on a request that otherwise asks it nothing,
// and later visits push them out.
fn cookie_of(now: &[String]) -> String {
    if now.is_empty() {
        return forgotten(VISITED_COOKIE);
    }
    let mut written = form_urlencoded::Serializer::new(String::new());
    for each in now {
        written.append_pair(FIELD, each);
    }
    kept_for_a_year(VISITED_COOKIE, &written.finish())
}
