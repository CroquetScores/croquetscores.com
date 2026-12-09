//! How a list was last sorted on a reader's device, which the next visit to its page begins from,
//! as `rememberedSorting.ts` keeps it for the TypeScript site. It is kept in a cookie and not in
//! the browser's own storage because the server sorts the page before it sends it: with the order
//! kept where only a script could read it, a reader would be shown the page's own order first and
//! watch it change, and the public pages need no scripting.
//!
//! Pressing a heading is a link, and a link followed from an email or a bookmark looks the same to
//! the server as one pressed. The two are told apart by what the heading's link says beside the
//! sorting: "keep" and the name of the list. The server then remembers the sorting, and sends the
//! reader on to the same address without it, so that what the reader is left looking at is an
//! address that can be linked to, and going back goes to the page before.
//!
//! A link from another site can set this cookie, since pressing a heading asks for a page and the
//! cross-site check is for requests that change something (cross_site.rs). What it changes is the
//! order a reader is shown lists of public tournaments in, which they put back with one press, so
//! it is not refused.

use std::collections::HashMap;

use axum::http::header::{CACHE_CONTROL, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use url::form_urlencoded;

use crate::cookies::decoded_cookie_of;
use crate::errors::encode_uri_component;
use crate::public::theme::{A_YEAR, KEPT_BY_THE_SERVER};

/// The name of the cookie the sortings are kept in.
pub const SORTING_COOKIE: &str = "sorting";

/// What a page asks, beside the sorting of its lists, to have them remembered.
pub const KEEP: &str = "keep";

/// What a page asks to have the sorting of a list forgotten.
pub const FORGET: &str = "forget";

/// One list that can be sorted: the name it is remembered under, the parts of a page's address
/// that sort it, and how the address asked sorts it, written as the page writes it, where that is
/// a sorting the page would honour.
pub struct Sortable {
    /// The name it is remembered under.
    pub name: String,
    /// The parts of the page's address that sort it.
    pub parameters: Vec<String>,
    /// How the address asked sorts it, or nothing where it says nothing the page would honour.
    pub written: Option<String>,
}

// A name is joined to its page's with a stop, which neither has in it, so that the lists of one
// page are never taken for another's.
fn key_of(page: &str, list: &str) -> String {
    format!("{page}.{list}")
}

// What the device keeps, in the order it was written. A cookie nobody can make sense of is a
// cookie that remembers nothing, however it came to be, which reading it as a query gives: what is
// not a pair of a name and a value is a name with nothing.
fn kept(headers: &HeaderMap) -> Vec<(String, String)> {
    decoded_cookie_of(headers, SORTING_COOKIE)
        .map(|written| {
            form_urlencoded::parse(written.as_bytes())
                .into_owned()
                .collect()
        })
        .unwrap_or_default()
}

/// How each list of `page` was last sorted on the device whose request carried `headers`, by the
/// list's name, written as it was by the page. Whether what was written is still a sorting the page
/// honours is for the page to say, since a page that stops offering a column should not be held to
/// what it once offered.
#[must_use]
pub fn remembered_of(headers: &HeaderMap, page: &str) -> HashMap<String, String> {
    let prefix = key_of(page, "");
    kept(headers)
        .into_iter()
        .filter_map(|(key, written)| {
            key.strip_prefix(&prefix)
                .map(|list| (list.to_owned(), written))
        })
        .collect()
}

/// The names an address gives for `keep` or `forget` in `given`, each of the times it gives it,
/// however it spelled them.
pub fn names_in<'a>(given: impl Iterator<Item = &'a str>) -> Vec<String> {
    given
        .flat_map(|one| one.split(','))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

// The values `fields` gives the field `name`, each of the times it gives it.
fn values_of<'a>(
    fields: &'a [(String, String)],
    name: &'a str,
) -> impl Iterator<Item = &'a str> + 'a {
    fields
        .iter()
        .filter(move |(field, _)| field == name)
        .map(|(_, value)| value.as_str())
}

/// The cookie that keeps `name` as `value` for a year, the way every cookie the site keeps for a
/// reader is kept, with the value encoded as the TypeScript site's cookies encode theirs.
#[must_use]
pub fn kept_for_a_year(name: &str, value: &str) -> String {
    format!(
        "{name}={}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
        encode_uri_component(value)
    )
}

/// The cookie that forgets `name`, as the TypeScript site clears one.
#[must_use]
pub fn forgotten(name: &str) -> String {
    format!(
        "{name}=; Max-Age=0; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT; HttpOnly; Secure; \
         SameSite=Lax"
    )
}

/// Remembers the sorting a reader pressed and forgets the one they put back, when the address
/// `address`, whose fields are `fields`, says either, and sends them on to the page without it,
/// with `cookies` set as well. Nothing is sent where the address says neither, for the page to be
/// drawn.
///
/// Only the lists the page has are heard: a name it does not have is not stored, so that a cookie
/// cannot be made to grow by an address. A sorting the page would not honour is not remembered
/// either, since the reader pressed nothing.
#[must_use]
pub fn settle_what_was_pressed(
    fields: &[(String, String)],
    address: &Uri,
    headers: &HeaderMap,
    page: &str,
    lists: &[Sortable],
    mut cookies: Vec<String>,
) -> Option<Response> {
    let to_keep = names_in(values_of(fields, KEEP));
    let to_forget = names_in(values_of(fields, FORGET));
    if to_keep.is_empty() && to_forget.is_empty() {
        return None;
    }

    // A request that names no list of this page's, as one asking only for the filter to be
    // remembered does, leaves the sorting alone rather than sending it again.
    let named = lists
        .iter()
        .any(|list| to_keep.contains(&list.name) || to_forget.contains(&list.name));
    let mut now = kept(headers);
    for list in lists {
        let key = key_of(page, &list.name);
        if to_forget.contains(&list.name) {
            now.retain(|(kept, _)| *kept != key);
        } else if to_keep.contains(&list.name)
            && let Some(written) = &list.written
        {
            set_in(&mut now, &key, written);
        }
    }
    if named {
        cookies.push(if now.is_empty() {
            forgotten(SORTING_COOKIE)
        } else {
            kept_for_a_year(SORTING_COOKIE, &written_as_a_query(&now))
        });
    }

    // What is left of the address: the reader's other choices as they were, and for a list put
    // back, nothing that sorted it.
    let asked = address.path();
    // A path starting with two slashes would be taken for another site's address by a browser
    // following the redirect, so it is never sent on as it is.
    let path = if asked.starts_with("//") {
        format!("/{}", asked.trim_start_matches('/'))
    } else {
        asked.to_owned()
    };
    let left: Vec<(String, String)> =
        form_urlencoded::parse(address.query().unwrap_or_default().as_bytes())
            .into_owned()
            .filter(|(name, _)| {
                name != KEEP
                    && name != FORGET
                    && !lists.iter().any(|list| {
                        to_forget.contains(&list.name) && list.parameters.contains(name)
                    })
            })
            .collect();
    let rest = written_as_a_query(&left);
    let location = if rest.is_empty() {
        path
    } else {
        format!("{path}?{rest}")
    };
    let mut response = (
        StatusCode::SEE_OTHER,
        [(CACHE_CONTROL, "private, no-store")],
    )
        .into_response();
    let answered = response.headers_mut();
    if let Ok(location) = HeaderValue::from_str(&location) {
        answered.insert(LOCATION, location);
    }
    for cookie in cookies {
        if let Ok(cookie) = HeaderValue::from_str(&cookie) {
            answered.append(SET_COOKIE, cookie);
        }
    }
    Some(response)
}

/// `pairs` with `name` set to `value`, as a browser's `URLSearchParams` sets one: where it was
/// first, with any other of the same name taken away, and at the end where it is new.
pub fn set_in(pairs: &mut Vec<(String, String)>, name: &str, value: &str) {
    let Some(first) = pairs.iter().position(|(named, _)| named == name) else {
        pairs.push((name.to_owned(), value.to_owned()));
        return;
    };
    value.clone_into(&mut pairs[first].1);
    let mut at = 0;
    pairs.retain(|(named, _)| {
        let kept = at <= first || named != name;
        at += 1;
        kept
    });
}

/// `pairs` written as a query, as a browser's `URLSearchParams` writes one.
#[must_use]
pub fn written_as_a_query(pairs: &[(String, String)]) -> String {
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}
