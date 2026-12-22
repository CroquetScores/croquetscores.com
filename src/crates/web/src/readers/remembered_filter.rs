//! What a reader narrowed the lists of tournaments by, which the next visit to a page of them
//! begins from: the country, a region of it and a sport. It is kept as the sorting is
//! (`remembered_sorting.rs`), in a cookie the server reads before it draws the page, and for the
//! same reason: with it kept where only a script could read it, the reader would be shown
//! everything first and watch it narrow.
//!
//! It differs from the sorting in who may set it. A link from another site can set a reader's
//! sorting, since all that changes is an order they put back with one press. A filter changes
//! which tournaments they are shown at all, and a reader who does not see one has no reason to
//! look for the form that took it away. So it is remembered only from a request the browser says
//! came from this website, as pressing the form or a flag does, and not from one that came from
//! another site, from a bookmark or from an address typed in, however they are worded. The page is
//! still drawn as such an address says, for that visit: only the remembering is refused.

use axum::http::HeaderMap;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;
use url::form_urlencoded;

use crate::readers::cookies::decoded_cookie_of;
use crate::readers::remembered_sorting::{
    KEEP, forgotten, kept_for_a_year, names_in, written_as_a_query,
};

/// The name of the cookie the filter is kept in.
pub const FILTER_COOKIE: &str = "filter";

/// What a page asks, beside the sorting of its lists, to have the filter remembered: the name the
/// filter is kept under in the page's address, as a list's sorting is.
pub const FILTER_LIST: &str = "filter";

/// The country, region and sport chosen, each only where it was.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// The country's code.
    pub country: Option<String>,
    /// The code of a region of that country.
    pub region: Option<String>,
    /// The sport's code.
    pub sport: Option<String>,
}

/// The code of the region of the country whose code is `country` that `region` finds, or nothing
/// where it finds none: a region is only a region of the country it is in. It is the region's
/// code now, so that a code it was once known by, a Spanish province's kept on a device or in a
/// link, is shown chosen as the community it is part of, which is what the list is narrowed to.
///
/// # Panics
///
/// Where the domain's tables of countries are at fault, as `Countries::there_are` says, which is
/// never so in practice.
#[must_use]
pub fn region_of(country: Option<&str>, region: &str) -> Option<String> {
    country
        .and_then(|code| Countries::there_are().find(code))
        .and_then(|country| country.find_region(region))
        .map(|found| found.code().to_owned())
}

// `chosen` less whatever `website` cannot mean by it: a country, region or sport it does not offer
// would be refused as a mistake. What the device remembers is held to this both ways, so that a
// filter is never stored that would not be shown, and one stored before the website changed is
// left out rather than refused, since the reader made no mistake.
fn meaningful(website: Website, chosen: Filter) -> Filter {
    let country = chosen
        .country
        .filter(|code| Countries::there_are().find(code).is_some());
    let sport = chosen.sport.filter(|code| {
        sports_offered(website.site())
            .iter()
            .any(|sport| sport.code() == code)
    });
    let region = chosen
        .region
        .and_then(|region| region_of(country.as_deref(), &region));
    Filter {
        country,
        region,
        sport,
    }
}

// The first of each field is taken, as reading the address takes it, so that a cookie written by
// hand with a field twice narrows as the same address would.
fn written(headers: &HeaderMap) -> Filter {
    let kept: Vec<(String, String)> =
        decoded_cookie_of(headers, FILTER_COOKIE).map_or_default(|written| {
            form_urlencoded::parse(written.as_bytes())
                .into_owned()
                .collect()
        });
    let first = |name: &str| {
        kept.iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.clone())
    };
    Filter {
        country: first("country"),
        region: first("region"),
        sport: first("sport"),
    }
}

/// The filter the device whose request carried `headers` remembers, less what `website` no longer
/// offers. Whether the sport is one the page honours is for the page to say.
///
/// # Panics
///
/// Where the domain's tables of countries are at fault, as `Countries::there_are` says, which is
/// never so in practice.
#[must_use]
pub fn remembered_filter_of(headers: &HeaderMap, website: Website) -> Filter {
    meaningful(website, written(headers))
}

/// Whether the reader pressed something that asks for the filter to be remembered, as the
/// address's fields `fields` say, and the browser says, in `headers`, that it was on this website
/// that they did. A request that says nothing of where it came from is not taken to have come from
/// here: a reader's browser says, and anything else has no cookies of a reader's to be set.
#[must_use]
pub fn asks_to_remember_filter(fields: &[(String, String)], headers: &HeaderMap) -> bool {
    let named = names_in(
        fields
            .iter()
            .filter(|(field, _)| field == KEEP)
            .map(|(_, value)| value.as_str()),
    );
    named.iter().any(|name| name == FILTER_LIST)
        && headers
            .get("sec-fetch-site")
            .is_some_and(|site| site.as_bytes() == b"same-origin")
}

/// The cookie that remembers `chosen` on `website`, or forgets the filter where there is nothing
/// in it to remember: "any" is not recorded, so a field left at it forgets what was remembered of
/// it. A page that has no sport to choose passes `keeps_sport` and leaves what was remembered of
/// the sport, which the device whose request carried `headers` keeps, as it was.
///
/// # Panics
///
/// Where the domain's tables of countries are at fault, as `Countries::there_are` says, which is
/// never so in practice.
#[must_use]
pub fn remember_filter(
    headers: &HeaderMap,
    website: Website,
    chosen: Filter,
    keeps_sport: bool,
) -> String {
    let sport = if keeps_sport {
        written(headers).sport
    } else {
        chosen.sport
    };
    let now = meaningful(website, Filter { sport, ..chosen });
    let stored: Vec<(String, String)> = [
        ("country", now.country),
        ("region", now.region),
        ("sport", now.sport),
    ]
    .into_iter()
    .filter_map(|(name, value)| value.map(|value| (name.to_owned(), value)))
    .collect();
    if stored.is_empty() {
        forgotten(FILTER_COOKIE)
    } else {
        kept_for_a_year(FILTER_COOKIE, &written_as_a_query(&stored))
    }
}
