//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`:
//! what the reader asked for, read from the page's address and carried from one page to the next.

use std::collections::HashMap;

use axum::http::header::LOCATION;
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::FilterChosen;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::readers::remembered_filter::{
    Filter, asks_to_remember_filter, region_of, remember_filter, remembered_filter_of,
};
use crate::readers::remembered_sorting::{
    Sortable, remembered_of, set_in, settle_what_was_pressed, written_as_a_query,
};

use super::sorting::{sorting_read, sorting_written};

/// What the reader asked of a page: what they narrowed its lists by, and how each of its lists is
/// sorted, by the name the list's sorting is kept under in the page's address.
#[derive(Debug)]
pub struct Asked {
    /// Where the page is.
    pub path: String,
    /// Whether the reader chooses the sport, or the page has one of its own, as a sport's page in
    /// a year has, and offers none to choose.
    pub offers_sport: bool,
    /// What the reader narrowed the lists by.
    pub chose: Filter,
    /// What of that the address itself says. Links to other lists and pages are made from this
    /// and not from what was chosen, so that a filter the device remembers is not copied into
    /// every address it leads to, where it would outlast the reader's changing it.
    pub in_address: Filter,
    /// How the address says each list is sorted, by the name its sorting is kept under, in the
    /// order of the page's lists.
    pub sorting: Vec<(String, Option<String>)>,
    /// How each list was last sorted on the reader's device, which sorts it where the address says
    /// nothing it can use.
    pub remembered: HashMap<String, String>,
    /// What else the page's address carries and every link on it keeps, such as the days a page of
    /// tournaments is of, by name. Nothing, for the pages that have none (see [`carrying`]).
    pub carried: Vec<(String, String)>,
}

/// The value the address's fields `fields` give `name`: an empty one is a choice left at "any",
/// which is how the form sends it, and one given twice is taken as it was first given.
pub(crate) fn one_of(fields: &[(String, String)], name: &str) -> Option<String> {
    fields
        .iter()
        .find(|(field, _)| field == name)
        .map(|(_, value)| value)
        .filter(|value| !value.is_empty())
        .cloned()
}

// Whether the address says anything of what it is filtered by. An empty choice is "any", which is
// not recorded anywhere and so says nothing: a reader who chose "any" has had what was remembered
// of it forgotten, and an address that carries an empty choice is not one that asks for the
// remembered filter to be set aside. A sport is nothing the address of a page that offers none to
// choose can say, so a sport there sets nothing aside.
fn says_of_filter(fields: &[(String, String)], offers_sport: bool) -> bool {
    ["country", "region", "sport"]
        .into_iter()
        .filter(|name| offers_sport || *name != "sport")
        .any(|name| one_of(fields, name).is_some())
}

/// What a request whose address has the fields `fields` and which carried `headers` asked of the
/// page at `path` on `website`, whose lists keep their sorting under `tables` and are remembered
/// as the page `page`'s, and which offers a sport to choose where `offers_sport` says. A region is
/// kept only where it is one of the country chosen. One left chosen when another country was
/// chosen is still the old country's, since the form offered the old country's regions until it
/// was sent, so it is dropped rather than refused. A sport is kept only where the page offers one.
///
/// Where the address says nothing of the filter, it is the one the device remembers (see
/// [`settled_when_pressed`]).
///
/// # Panics
///
/// Where the domain's tables of countries are at fault, as `Countries::there_are` says, which is
/// never so in practice.
#[must_use]
pub fn asked_of(
    fields: &[(String, String)],
    headers: &HeaderMap,
    website: Website,
    path: &str,
    page: &str,
    tables: &[&str],
    offers_sport: bool,
) -> Asked {
    let chosen_by_address = says_of_filter(fields, offers_sport);
    let said = if chosen_by_address {
        Filter {
            country: one_of(fields, "country"),
            region: one_of(fields, "region"),
            sport: one_of(fields, "sport"),
        }
    } else {
        remembered_filter_of(headers, website)
    };
    let region = said
        .region
        .and_then(|region| region_of(said.country.as_deref(), &region));
    let chose = Filter {
        region,
        sport: said.sport.filter(|_| offers_sport),
        ..said
    };
    Asked {
        path: path.to_owned(),
        offers_sport,
        in_address: if chosen_by_address {
            chose.clone()
        } else {
            Filter::default()
        },
        chose,
        sorting: tables
            .iter()
            .map(|table| ((*table).to_owned(), one_of(fields, table)))
            .collect(),
        remembered: remembered_of(headers, page),
        carried: Vec::new(),
    }
}

/// `asked` carrying what the address's fields `fields` give each of `names`, in that order, as
/// the page of tournaments in days carries its days, so that every link on the page keeps them.
#[must_use]
pub fn carrying(asked: Asked, fields: &[(String, String)], names: &[&str]) -> Asked {
    let carried = names
        .iter()
        .filter_map(|name| one_of(fields, name).map(|value| ((*name).to_owned(), value)))
        .collect();
    Asked { carried, ..asked }
}

/// What `asked` carries under `name`, if anything.
#[must_use]
pub fn carried(asked: &Asked, name: &str) -> Option<String> {
    asked
        .carried
        .iter()
        .find(|(carried, _)| carried == name)
        .map(|(_, value)| value.clone())
}

/// What the reader chose, as the operations that list tournaments are asked it.
#[must_use]
pub fn chosen_of(asked: &Asked) -> FilterChosen {
    FilterChosen {
        country: asked.chose.country.clone(),
        region: asked.chose.region.clone(),
        sport: asked.chose.sport.clone(),
        first_day: None,
        last_day: None,
    }
}

/// Where the tournaments from one day to another are listed (`tournaments_in_days.rs`).
pub const DAYS_PATH: &str = "/tournaments";

/// Sends a reader who chose days, as the address's fields `fields` say, on a page whose lists are
/// of something else to the page of the tournaments in them, with the filter they chose and
/// `sport`, which a sport's page has as its own. A form can
/// only be sent to one place, so the page it is sent to decides where the reader goes, and it works
/// with no scripting. Nothing is sent where no day was chosen, and the page goes on to be drawn. A
/// From alone is sent as it is, and is every tournament starting from it. A To alone is sent as it
/// is too, for the page it leads to to refuse as the filter refuses it, rather than this page
/// saying it in its own words.
#[must_use]
pub fn send_to_days_chosen(fields: &[(String, String)], sport: Option<&str>) -> Option<Response> {
    let from = one_of(fields, "from");
    let to = one_of(fields, "to");
    if from.is_none() && to.is_none() {
        return None;
    }
    let chose = Filter {
        country: one_of(fields, "country"),
        region: one_of(fields, "region"),
        sport: sport.map(str::to_owned).or_else(|| one_of(fields, "sport")),
    };
    let carried: Vec<(String, String)> = [("from", from), ("to", to)]
        .into_iter()
        .filter_map(|(name, day)| day.map(|day| (name.to_owned(), day)))
        .collect();
    Some(redirected(&address_of(DAYS_PATH, &chose, &[], &carried)))
}

// Sent on to `location`, as a form's answer is, to be asked for again.
pub(crate) fn redirected(location: &str) -> Response {
    let mut response = StatusCode::SEE_OTHER.into_response();
    if let Ok(location) = HeaderValue::from_str(location) {
        response.headers_mut().insert(LOCATION, location);
    }
    response
}

/// Remembers a sorting the reader pressed, or forgets one they put back, and the filter they sent
/// where they asked for it to be remembered, and sends them on to the page without it. Nothing is
/// sent where they did neither, and the page goes on to be drawn. See `remembered_sorting.rs`. A
/// page that offers no sport to choose, as `offers_sport` says, sends none, so what was remembered
/// of the sport is left as it was rather than forgotten.
///
/// # Panics
///
/// Where the domain's tables of countries are at fault, as `Countries::there_are` says, which is
/// never so in practice.
#[must_use]
pub fn settled_when_pressed(
    fields: &[(String, String)],
    address: &Uri,
    headers: &HeaderMap,
    website: Website,
    page: &str,
    tables: &[&str],
    offers_sport: bool,
) -> Option<Response> {
    let mut cookies = Vec::new();
    if asks_to_remember_filter(fields, headers) {
        cookies.push(remember_filter(
            headers,
            website,
            Filter {
                country: one_of(fields, "country"),
                region: one_of(fields, "region"),
                sport: one_of(fields, "sport"),
            },
            !offers_sport,
        ));
    }
    let lists: Vec<Sortable> = tables
        .iter()
        .map(|table| Sortable {
            name: (*table).to_owned(),
            parameters: vec![(*table).to_owned()],
            written: sorting_read(one_of(fields, table).as_deref()).map(sorting_written),
        })
        .collect();
    settle_what_was_pressed(fields, address, headers, page, &lists, cookies)
}

// The address of the page at `path` with `chose`, `carried` and `sorting` said of it.
fn address_of(
    path: &str,
    chose: &Filter,
    sorting: &[(String, Option<String>)],
    carried: &[(String, String)],
) -> String {
    let mut said: Vec<(String, String)> = Vec::new();
    let filter = [
        ("country", &chose.country),
        ("region", &chose.region),
        ("sport", &chose.sport),
    ];
    for (name, value) in filter {
        if let Some(value) = value {
            set_in(&mut said, name, value);
        }
    }
    for (name, value) in carried {
        set_in(&mut said, name, value);
    }
    for (name, value) in sorting {
        if let Some(value) = value {
            set_in(&mut said, name, value);
        }
    }
    let query = written_as_a_query(&said);
    if query.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{query}")
    }
}

// The page's address with the sorting `changed` and the filter `chose` said of it, and everything
// else as asked. What is changed takes the place of what was asked under the same name, and comes
// after the rest where nothing was.
pub(super) fn address_with(asked: &Asked, changed: &[(&str, String)], chose: &Filter) -> String {
    let mut sorting = asked.sorting.clone();
    for (name, value) in changed {
        match sorting.iter_mut().find(|(table, _)| table == name) {
            Some(was) => was.1 = Some(value.clone()),
            None => sorting.push(((*name).to_owned(), Some(value.clone()))),
        }
    }
    address_of(&asked.path, chose, &sorting, &asked.carried)
}

/// `path` with what the reader narrowed by, `chose`, for a link that moves to another page of the
/// same lists: a year's tournaments, say, from the home page. The filter is what the reader is
/// looking at, so it goes with them. The sorting does not, since the lists of one page are not the
/// lists of another and a name kept for one means nothing to the next.
#[must_use]
pub fn keeping_filter(chose: &Filter, path: &str) -> String {
    address_of(path, chose, &[], &[])
}
