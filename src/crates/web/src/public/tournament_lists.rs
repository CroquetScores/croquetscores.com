//! What the pages that list a website's tournaments share: so far the home page's two lists
//! (home.rs), a year's months, each a table named by the month's own button (year.rs), and the
//! tournaments from one day to another, whose dates say their year (`tournaments_in_days.rs`). Each
//! list is a table of the tournaments' dates, sports, flags and names that can be sorted by its
//! dates or its names; every list on a page is narrowed together by a country, a region of it and a
//! sport, which a tournament's flag narrows to its own country; and the years there are tournaments
//! in are the secondary navigation.
//!
//! None of it needs scripting. A column is sorted by a link and the lists narrowed by a form sent
//! with GET, so that everything the reader chose is in the page's address: it can be linked to, it
//! is there when the page is opened again, and going back undoes it.
//!
//! A list in the order it was given, and a year marked as this one on a phone, come with the
//! page that draws them.

use std::collections::HashMap;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, LOCATION, VARY};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::{by_name, by_name_in};
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;
use sha2::{Digest, Sha256};

use crate::assets::Assets;
use crate::country_order::{CountryToChoose, in_country_groups};
use crate::dates::{dated, dated_with_year, day_written};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, render};
use crate::public::PublicPages;
use crate::reader::{has_password, reader_known, signed_in};
use crate::remembered_filter::{
    FILTER_LIST, Filter, asks_to_remember_filter, region_of, remember_filter, remembered_filter_of,
};
use crate::remembered_sorting::{
    FORGET, KEEP, Sortable, remembered_of, set_in, settle_what_was_pressed, written_as_a_query,
};
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;

// Sorting ------------------------------------------------------------------------------------

/// A column a list can be sorted by. The flags' column is not among them: a flag says what it is,
/// so its column has no heading to press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// The tournament's days.
    Date,
    /// The tournament's name.
    Name,
}

impl Column {
    pub(crate) fn written(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Name => "name",
        }
    }

    pub(crate) fn words(self) -> &'static str {
        match self {
            Self::Date => "tournamentList.column.date",
            Self::Name => "tournamentList.column.name",
        }
    }
}

/// Which way a list is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// From the smallest.
    Up,
    /// From the largest.
    Down,
}

impl Order {
    pub(crate) fn written(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    pub(crate) fn aria_sort(self) -> &'static str {
        match self {
            Self::Up => "ascending",
            Self::Down => "descending",
        }
    }

    // Drawn as words would be, rather than as a picture, so that it takes the colour of the
    // heading it is in. Hidden from a screen reader, which is told by aria-sort instead.
    pub(crate) fn arrow(self) -> &'static str {
        match self {
            Self::Up => "↑",
            Self::Down => "↓",
        }
    }
}

/// What a list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sorting {
    /// The column.
    pub column: Column,
    /// Which way.
    pub order: Order,
}

// Written into the address as the column and which way, as "name-up".
pub(crate) fn sorting_written(sorting: Sorting) -> String {
    format!("{}-{}", sorting.column.written(), sorting.order.written())
}

// Anything that is not a sorting this page would write is taken as no sorting at all rather than
// refused: sorting is a convenience, and an address that says something odd about it still says
// what the reader came for. Read by its first two parts.
pub(crate) fn sorting_read(written: Option<&str>) -> Option<Sorting> {
    let mut parts = written.unwrap_or_default().split('-');
    let column = match parts.next() {
        Some("date") => Column::Date,
        Some("name") => Column::Name,
        _ => return None,
    };
    let order = match parts.next() {
        Some("up") => Order::Up,
        Some("down") => Order::Down,
        _ => return None,
    };
    Some(Sorting { column, order })
}

// Pressing the column sorted by turns it round, and any other sorts by it from the smallest up.
pub(crate) fn pressed(column: Column, now: Option<Sorting>) -> Sorting {
    match now {
        Some(now) if now.column == column => Sorting {
            column,
            order: match now.order {
                Order::Up => Order::Down,
                Order::Down => Order::Up,
            },
        },
        _ => Sorting {
            column,
            order: Order::Up,
        },
    }
}

// The rows of `listed` sorted by `sorting`, with the names in the order of the language tagged
// `language`, rows alike in it keeping the order they were listed in, which a stable sort leaves
// them in. A day is written as the year, the month and the day, so its writing sorts as the day
// does.
fn sorted<'a>(
    listed: &'a [TournamentOfWebsite],
    sorting: Option<Sorting>,
    language: &str,
) -> Vec<&'a TournamentOfWebsite> {
    sorted_by(listed, sorting, language, |tournament| {
        (&tournament.starts, &tournament.name)
    })
}

/// The rows of `listed` sorted as the lists of tournaments are, by `sorting`, each row's start
/// and name being what `keys` says of it, as the search's rows are sorted by their tournament's
/// start and their own name.
///
/// # Panics
///
/// Never in practice: only where `by_name` does, and it says why it does not.
pub(crate) fn sorted_by<'a, T>(
    listed: &'a [T],
    sorting: Option<Sorting>,
    language: &str,
    keys: impl Fn(&T) -> (&str, &str),
) -> Vec<&'a T> {
    let mut rows: Vec<&T> = listed.iter().collect();
    let Some(sorting) = sorting else {
        return rows;
    };
    // A language whose names cannot be put in order is put in the order of English, which every
    // reader is offered.
    let in_language = by_name_in(language).ok();
    let by = |one: &T, other: &T| {
        let ((one_starts, one_name), (other_starts, other_name)) = (keys(one), keys(other));
        match sorting.column {
            Column::Date => one_starts.cmp(other_starts),
            Column::Name => in_language.as_ref().map_or_else(
                || by_name(one_name, other_name),
                |by_name| by_name(one_name, other_name),
            ),
        }
    };
    rows.sort_by(|one, other| match sorting.order {
        Order::Up => by(one, other),
        Order::Down => by(other, one),
    });
    rows
}

// What the reader asked for -------------------------------------------------------------------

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
fn address_with(asked: &Asked, changed: &[(&str, String)], chose: &Filter) -> String {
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

// A table ----------------------------------------------------------------------------------

/// One of a page's lists, and what it is headed and says.
#[derive(Debug)]
pub struct Listing<'a> {
    /// The name its sorting is kept under in the page's address.
    pub table: &'a str,
    /// Its heading, already in the reader's language.
    pub heading: &'a str,
    /// The id of what names it where something on the page around it does, as a year's month is
    /// named by its own button, so that it is not headed twice; nothing where its heading does.
    pub named_by: Option<&'a str>,
    /// What it says when there is nothing in it, already in the reader's language.
    pub none: &'a str,
    /// What is in it.
    pub listed: &'a [TournamentOfWebsite],
    /// What it is sorted by when the reader has said nothing, or nothing where it is in an order
    /// no column shows.
    pub sorted_at_first: Option<Sorting>,
    /// Whether each row's dates say their year, for a list over more than one.
    pub with_year: bool,
    /// This year, where a list whose dates say their year marks the ones that are it, which a phone
    /// leaves out to give the names the room (assets/site.css); nothing where none is marked.
    pub this_year: Option<&'a str>,
    /// Whether the list is in the order it was given and is not one to sort, as the tournaments a
    /// reader visited are, latest first. It has no column headings to press and no way back to a
    /// usual order.
    pub unsorted: bool,
    /// Where each row's button that removes it from the list posts, as the tournaments a reader
    /// visited each have, since that list is the reader's own to change; nothing where the list
    /// is the site's and has no such button.
    pub removed_at: Option<&'a str>,
    /// Anything said beneath the table, already escaped.
    pub after: &'a str,
}

// Dates that run from one month into another, as "29 Oct-03 Dec", are the only ones too long for
// the narrow column a phone gives them. They may be broken before the hyphen that joins the two
// ends, and nowhere else, so that each end stays whole and the second line begins with the hyphen
// that says it is the other end. The dates of one month, "19-21 Nov", have no space before their
// hyphen and are left whole, which is how the column comes to be as wide as they are and no wider
// (assets/site.css).
fn dates_broken(written: &str) -> String {
    match written.find('-') {
        Some(hyphen) if written[..hyphen].contains(' ') => format!(
            r#"<span class="date-part">{}</span><wbr><span class="date-part">{}</span>"#,
            escape(&written[..hyphen]),
            escape(&written[hyphen..])
        ),
        _ => format!(r#"<span class="date-part">{}</span>"#, escape(written)),
    }
}

// The dates of `tournament` as `listing` says them: with their year where it is a list over more
// than one, each year marked where it is this year.
fn dates_of(listing: &Listing<'_>, tournament: &TournamentOfWebsite, language: &str) -> String {
    let (starts, finishes) = (&tournament.starts, &tournament.finishes);
    if !listing.with_year {
        return dates_broken(&dated(starts, finishes, language));
    }
    let Some(this_year) = listing.this_year else {
        return dates_broken(&dated_with_year(starts, finishes, language));
    };
    dates_of_any_year(starts, finishes, language, this_year)
}

/// The dates from `starts` to `finishes`, each written as the year, the month and the day, as the
/// lists of tournaments of any year write them, already escaped: each year marked where it is
/// `this_year`, so that a phone can leave out the year a reader is in and put any other on a line
/// of its own, and dates that run into another month broken before their hyphen
/// (assets/site.css). The tournaments a reader visited, those a search finds and a player's are
/// all of any year, and are written by this alone so that they cannot come to differ.
#[must_use]
pub fn dates_of_any_year(starts: &str, finishes: &str, language: &str, this_year: &str) -> String {
    let year = |said: &str| {
        format!(
            r#"<span class="date-year{}"> {}</span>"#,
            if said == this_year {
                " date-year-current"
            } else {
                ""
            },
            escape(said)
        )
    };
    let start_year = starts.get(0..4).unwrap_or_default();
    let finish_year = finishes.get(0..4).unwrap_or_default();
    if start_year == finish_year {
        return format!(
            "{}{}",
            dates_broken(&dated(starts, finishes, language)),
            year(start_year)
        );
    }
    format!(
        r#"<span class="date-part">{}</span>{}<wbr><span class="date-part">-{}</span>{}"#,
        escape(&day_written(starts, language)),
        year(start_year),
        escape(&day_written(finishes, language)),
        year(finish_year)
    )
}

// The heading over `column` of `listing`, which sorts the list by it when it is pressed.
fn column_heading(
    listing: &Listing<'_>,
    asked: &Asked,
    sorting: Option<Sorting>,
    column: Column,
    speaking: &Speaking<'_>,
) -> String {
    // Said in words and not pressed, since the list is in the order it was given. The headings
    // are still drawn, as they are what the columns' widths and colours are set on.
    if listing.unsorted {
        return format!(
            r#"                <th scope="col">{}</th>"#,
            escape(&speaking.say(column.words(), &HashMap::new()))
        );
    }
    let marked = sorting
        .filter(|sorting| sorting.column == column)
        .map(|sorting| sorting.order);
    // "keep" is what tells the server the reader pressed it, and not that a link to the page
    // was followed (remembered_sorting.rs).
    let href = address_with(
        asked,
        &[
            (listing.table, sorting_written(pressed(column, sorting))),
            (KEEP, listing.table.to_owned()),
        ],
        &asked.in_address,
    );
    format!(
        r#"                <th scope="col"{}><a href="{}">{}{}</a></th>"#,
        marked.map_or_else(String::new, |order| format!(
            r#" aria-sort="{}""#,
            order.aria_sort()
        )),
        escape(&href),
        marked.map_or_else(String::new, |order| format!(
            r#"<span class="sort-arrow" aria-hidden="true">{}</span>"#,
            order.arrow()
        )),
        escape(&speaking.say(column.words(), &HashMap::new())),
    )
}

// A flag leads to the page narrowed to its country, keeping how each list is sorted and the
// sport chosen. A region chosen is dropped, since the flag is the whole country's. It is named
// by what pressing it does, and the picture in it by nothing, so that a screen reader says it
// once.
fn flag_of(
    tournament: &TournamentOfWebsite,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let Some(country) = Countries::there_are().find(&tournament.country) else {
        return String::new();
    };
    let narrowed = address_with(
        asked,
        &[(KEEP, FILTER_LIST.to_owned())],
        &Filter {
            country: Some(tournament.country.clone()),
            region: None,
            ..asked.chose.clone()
        },
    );
    let name = speaking.say(&format!("country.{}", tournament.country), &HashMap::new());
    let only = speaking.say(
        "tournamentList.onlyIn",
        &HashMap::from([("country", name.as_str())]),
    );
    format!(
        r#"<a href="{}" aria-label="{}"><img src="{}" alt="" /></a>"#,
        escape(&narrowed),
        escape(&only),
        escape(&assets.url(&format!("images/{}", country.flag().relative_path())))
    )
}

// The button that removes `tournament` from a list the reader can change, a form posted to
// `removed_at` so that it works with no scripting. It shows a cross, hidden from a screen reader,
// and is named for its tournament, so that a screen reader's list of buttons tells them apart and
// the word is there as a tooltip for whoever is not sure what the cross does. A cross rather than
// the word, since on a phone the word would take room the name is already short of.
fn remove_of(
    tournament: &TournamentOfWebsite,
    removed_at: &str,
    speaking: &Speaking<'_>,
) -> String {
    let named = speaking.say(
        "home.visitedTournaments.remove",
        &HashMap::from([("name", tournament.name.as_str())]),
    );
    format!(
        r#"<form method="post" action="{}"><input type="hidden" name="remove" value="{}" /><button type="submit" class="tournament-remove-button" aria-label="{named}" title="{named}"><span aria-hidden="true">×</span></button></form>"#,
        escape(removed_at),
        escape(&tournament.address),
        named = escape(&named),
    )
}

// A row is drawn the same however the list is sorted, so it is drawn on its own.
fn row_of(
    listing: &Listing<'_>,
    tournament: &TournamentOfWebsite,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    format!(
        r#"                <tr{}>
                  <td class="tournament-dates">{}</td>
                  <td class="tournament-sport"><span class="sport-code sport-{}">{}</span></td>
                  <td class="tournament-flag">{}</td>
                  <td><a class="tournament-name" href="/{}">{}</a></td>{}
                </tr>"#,
        if tournament.national || tournament.international {
            " data-bold"
        } else {
            ""
        },
        dates_of(listing, tournament, speaking.language.tag),
        escape(&tournament.sport),
        escape(&tournament.sport.to_uppercase()),
        flag_of(tournament, asked, speaking, assets),
        escape(&tournament.address),
        escape(&tournament.name),
        listing
            .removed_at
            .map_or_else(String::new, |removed_at| format!(
                r#"
                  <td class="tournament-remove">{}</td>"#,
                remove_of(tournament, removed_at, speaking)
            )),
    )
}

// How each table is sorted, as hidden fields of the filter's form, kept as the reader left them,
// since what sorts a table is not what the form is about.
fn sortings_kept(asked: &Asked) -> Vec<String> {
    asked
        .sorting
        .iter()
        .filter_map(|(table, written)| {
            written.as_ref().map(|written| {
                format!(
                    r#"            <input type="hidden" name="{}" value="{}" />"#,
                    escape(table),
                    escape(written)
                )
            })
        })
        .collect()
}

// The country to narrow the lists to, from every country there is, in the groups every list of
// countries puts them in.
fn country_field(asked: &Asked, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let every = Countries::there_are()
        .all()
        .into_iter()
        .map(|country| Choice {
            value: country.code().to_owned(),
            words: say(&format!("country.{}", country.code())),
        })
        .collect();
    let countries = match by_name_in(speaking.language.tag) {
        Ok(by_name) => in_country_groups(every, by_name),
        Err(_) => in_country_groups(every, by_name),
    };
    field(
        "country",
        &say("tournamentList.filter.country"),
        &options(
            &countries,
            &say("tournamentList.filter.anyCountry"),
            asked.chose.country.as_deref(),
        ),
    )
}

/// `listing`, as a table of its tournaments under its heading, for `asked`, in the reader's
/// language.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's tables of countries are at fault, as `Countries::there_are` says, which is never so
/// in practice. Nor where `sorted_by` does, and it says why it does not.
#[must_use]
pub fn table(
    listing: &Listing<'_>,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let in_address = asked
        .sorting
        .iter()
        .find(|(table, _)| table == listing.table)
        .and_then(|(_, written)| written.as_deref());
    // What the address says, then what the device remembers, then the order the list begins in.
    let remembered = if listing.unsorted {
        None
    } else {
        sorting_read(asked.remembered.get(listing.table).map(String::as_str))
    };
    let sorting = if listing.unsorted {
        None
    } else {
        sorting_read(in_address)
            .or(remembered)
            .or(listing.sorted_at_first)
    };
    // The sports' column after the dates and the flags' after that, with nothing over either, and
    // then the names, and last, where the list has them, the buttons that remove a row, with
    // nothing over them either. The buttons are at the far end of the row, away from where the
    // name begins, so that a press meant for one is not taken for the other.
    let mut headings = vec![
        column_heading(listing, asked, sorting, Column::Date, speaking),
        r#"                <td class="tournament-sport"></td>"#.to_owned(),
        r#"                <td class="tournament-flag"></td>"#.to_owned(),
        column_heading(listing, asked, sorting, Column::Name, speaking),
    ];
    if listing.removed_at.is_some() {
        headings.push(r#"                <td class="tournament-remove"></td>"#.to_owned());
    }
    let headings = headings.join("\n");
    let rows = sorted(listing.listed, sorting, speaking.language.tag)
        .into_iter()
        .map(|tournament| row_of(listing, tournament, asked, speaking, assets))
        .collect::<Vec<_>>()
        .join("\n");
    let body = if rows.is_empty() {
        String::new()
    } else {
        format!(
            r"
              <tbody>
{rows}
              </tbody>"
        )
    };
    let usual = if remembered.is_some() {
        format!(
            r#"
            <p class="tournament-list-usual"><a href="{}">{}</a></p>"#,
            escape(&address_with(
                asked,
                &[(FORGET, listing.table.to_owned())],
                &asked.in_address
            )),
            escape(&say("tournamentList.usualOrder"))
        )
    } else {
        String::new()
    };
    let none = if listing.listed.is_empty() {
        format!(
            r#"
            <p class="tournament-list-none">{}</p>"#,
            escape(listing.none)
        )
    } else {
        String::new()
    };
    let table = escape(listing.table);
    let id = format!("{}-heading", listing.table);
    let heading = match listing.named_by {
        Some(_) => String::new(),
        None => format!(
            r#"
            <h2 id="{}">{}</h2>"#,
            escape(&id),
            escape(listing.heading)
        ),
    };
    format!(
        r#"          <section class="tournament-list" data-list="{table}" aria-labelledby="{}">{heading}
            <table>
              <thead>
                <tr>
{headings}
                </tr>
              </thead>{body}
            </table>{ROWS_SCRIPT}{usual}{none}{}
          </section>"#,
        escape(listing.named_by.unwrap_or(&id)),
        listing.after,
    )
}

// A press on a row beyond its link follows the name's link, in every browser. The name's link
// reaching over the whole row did that without scripting, but Safari does not make a row the box a
// link reaches over, and the link reached over the page: header and all (home.feature). So the
// link reaches over its own cell, and this does the rest. A press on a link is left to the link,
// and so is one that ends a selection of words, which is not a press to go anywhere. A press on a
// button is left to the button too, as the one that removes a tournament the reader visited is,
// or it would remove the tournament and open it as well. So is one anywhere in that button's cell,
// which a long name that wraps makes taller than the button: a press that just misses the cross
// was meant for it, and is not to open the tournament.
pub(crate) const ROWS_SCRIPT: &str = r#"
            <script>
              (function () {
                var list = document.currentScript.parentElement;
                list.classList.add("tournament-list-pressable");
                list.addEventListener("click", function (event) {
                  var row = event.target.closest("tbody tr");
                  if (row === null || event.target.closest("a, button, .tournament-remove") !== null) return;
                  if (String(window.getSelection()) !== "") return;
                  var link = row.querySelector(".tournament-name");
                  if (link !== null) link.click();
                });
              })();
            </script>"#;

// The filter ---------------------------------------------------------------------------------

// A choice in a list to choose from: what is sent, and what the reader is shown.
struct Choice {
    value: String,
    words: String,
}

impl CountryToChoose for Choice {
    fn code(&self) -> &str {
        &self.value
    }

    fn name(&self) -> &str {
        &self.words
    }
}

// Groups are told apart by a line, which a browser draws in its list.
fn options(groups: &[Vec<Choice>], any: &str, chosen: Option<&str>) -> String {
    let mut lines = vec![format!(
        r#"                <option value="">{}</option>"#,
        escape(any)
    )];
    for (at, choices) in groups.iter().enumerate() {
        if at > 0 {
            lines.push("                <hr>".to_owned());
        }
        for choice in choices {
            lines.push(format!(
                r#"                <option value="{}"{}>{}</option>"#,
                escape(&choice.value),
                if Some(choice.value.as_str()) == chosen {
                    " selected"
                } else {
                    ""
                },
                escape(&choice.words)
            ));
        }
    }
    lines.join("\n")
}

// A country that is not divided into regions is its own one region, coded as the country is, and
// offers nothing to narrow it further by.
fn is_divided(country: &Country) -> bool {
    country.regions().len() > 1
        || country
            .regions()
            .first()
            .is_none_or(|region| region.code() != country.code())
}

// Labelled by a label of its own rather than one wrapped round it, which would name the list by
// what it has chosen as well as by what it is.
fn field(name: &str, label: &str, choices: &str) -> String {
    format!(
        r#"            <span class="tournament-filter-field">
              <label for="filter-{name}">{}</label>
              <select id="filter-{name}" name="{name}">
{choices}
              </select>
            </span>"#,
        escape(label)
    )
}

// A day to choose, in the control a browser draws for one, which sends it as the year, the month
// and the day that the page's address says it in, opening on `day` where the page carries one.
fn day_field(name: &str, label: &str, day: Option<&str>) -> String {
    format!(
        r#"<span class="tournament-filter-field">
              <label for="filter-{name}">{}</label>
              <input id="filter-{name}" name="{name}" type="date" value="{}" />
            </span>"#,
        escape(label),
        escape(day.unwrap_or_default())
    )
}

// The script of the region list following the country, the same on every page, so that the policy
// for what a page may run can name it by its hash (security_headers.rs). The words it shows are
// given beside it, on its element.
pub(crate) const REGIONS_SCRIPT: &str = r#"
            (function () {
              // The words, in the reader's language, given beside the script rather than in it,
              // so that the script is the same on every page and the policy can name it.
              var said = document.currentScript.dataset;
              var country = document.getElementById("filter-country");
              if (!country || !window.fetch) return;
              var known = null;
              var show = function (regions) {
                var old = document.getElementById("filter-region");
                if (old) old.parentNode.remove();
                if (!regions) return;
                var span = document.createElement("span");
                span.className = "tournament-filter-field";
                var words = document.createElement("label");
                words.htmlFor = "filter-region";
                words.textContent = said.label;
                var select = document.createElement("select");
                select.id = "filter-region";
                select.name = "region";
                var any = document.createElement("option");
                any.value = "";
                any.textContent = said.anyRegion;
                select.appendChild(any);
                regions.forEach(function (region) {
                  var option = document.createElement("option");
                  option.value = region.code;
                  option.textContent = region.name;
                  select.appendChild(option);
                });
                span.appendChild(words);
                span.appendChild(select);
                country.parentNode.parentNode.insertBefore(span, country.parentNode.nextSibling);
              };
              country.addEventListener("change", function () {
                var code = country.value;
                // The old regions are the old country's, so they go at once.
                show(null);
                // The notice is about the region chosen, which has just gone.
                var notice = document.querySelector(".tournament-filter-notice");
                if (notice) notice.remove();
                if (!code) return;
                var load = known
                  ? Promise.resolve(known)
                  : fetch("/api/v1/countries")
                      .then(function (response) { return response.json(); })
                      .then(function (said) { known = said.countries; return known; });
                load.then(function (countries) {
                  // Another country may have been chosen while this loaded.
                  if (country.value !== code) return;
                  var chosen = countries.filter(function (each) { return each.code === code; })[0];
                  if (chosen && (chosen.regions.length > 1 || (chosen.regions[0] && chosen.regions[0].code !== code))) {
                    show(chosen.regions);
                  }
                }).catch(function () {});
              });
            })();
          "#;

// Makes the region list follow the country as it is chosen, so that a reader is not made to send
// the form to see the regions of the country. The form still works without it, sending the country
// and offering the regions on the page that comes back, so this is only a shortcut and nothing
// depends on it. The regions are fetched from the countries the public API lists, once and on the
// first choice, rather than written into every page, since they run to hundreds. Built with the DOM
// and never as markup, since a region is a name somebody typed.
fn regions_follow_country(label: &str, any_region: &str) -> String {
    format!(
        r#"
          <script data-label="{}" data-any-region="{}">{REGIONS_SCRIPT}</script>"#,
        escape(label),
        escape(any_region)
    )
}

// Tells the browser that To may not be before From, so that it stops the form where the reader is
// and says so beside To, in its own words and the reader's language. Without it the form is sent
// and the page of the days refuses it (TournamentFilter.FirstDayAfterLastDay), so that much is only
// a shortcut. The earliest To is set as either day is changed, and not written into the page or set
// as it opens: days nobody has touched are the ones the page was opened with, which were let
// through already, and a From that an address said and that is not a day would be an earliest day
// that is not one.
pub(crate) const TO_FOLLOWS_FROM: &str = r#"
          <script>
            (function () {
              var from = document.getElementById("filter-from");
              var to = document.getElementById("filter-to");
              if (!from || !to) return;
              from.form.addEventListener("input", function () {
                to.min = from.value;
              });
            })();
          </script>"#;

// Tournaments were given regions from November 2026, so a region chosen leaves out every earlier
// one. Below this many shown, the reader is more likely to be missing tournaments than to have
// found the few there are. The notice's words say when regions began in every language
// (tournamentList.filter.noRegionsBefore), so moving that date means changing them as well.
const FEW_TO_SHOW: usize = 20;

// Tournaments were given regions from this year, in November, which the notice's words say too.
const REGIONS_BEGAN_IN_YEAR: i32 = 2026;

/// How many tournaments a year's page tells the filter it shows: none in the year regions began and
/// the one after, as the page's owner asked, where a reader is likeliest to be looking for a
/// tournament that was added before them, and too many to matter in any other. The page's lists
/// are not counted, since they are made of months and not rows, so the notice is shown on those
/// two whenever a region is chosen, and never on another year's, where it would only mislead.
#[must_use]
pub fn shown_on_year_page(year: i32) -> usize {
    if year == REGIONS_BEGAN_IN_YEAR || year == REGIONS_BEGAN_IN_YEAR + 1 {
        0
    } else {
        usize::MAX
    }
}

/// The form that narrows every list on the page, sent back to the page, for `asked` on `website`
/// in the reader's language. With a region chosen and fewer than twenty tournaments shown across
/// the page's lists, `shown`, it is followed by a note on why there are so few.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does. Where the domain's tables of countries are at fault, as
/// `Countries::there_are` says, which is never so in practice. Nor where `by_name` does, and it
/// says why it does not.
#[must_use]
pub fn filter(website: Website, asked: &Asked, speaking: &Speaking<'_>, shown: usize) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let country = asked
        .chose
        .country
        .as_deref()
        .and_then(|code| Countries::there_are().find(code));
    let mut fields = sortings_kept(asked);
    fields.push(format!(
        r#"            <input type="hidden" name="{KEEP}" value="{FILTER_LIST}" />"#
    ));
    fields.push(country_field(asked, speaking));
    if let Some(country) = country.filter(|country| is_divided(country)) {
        let regions: Vec<Choice> = country
            .regions()
            .iter()
            .map(|region| Choice {
                value: region.code().to_owned(),
                words: region.name().to_owned(),
            })
            .collect();
        fields.push(field(
            "region",
            &say("tournamentList.filter.region"),
            &options(
                &[regions],
                &say("tournamentList.filter.anyRegion"),
                asked.chose.region.as_deref(),
            ),
        ));
    }
    if asked.offers_sport {
        let sports: Vec<Choice> = sports_offered(website.site())
            .iter()
            .map(|sport| Choice {
                value: sport.code().to_owned(),
                words: say(&format!("sport.{}", sport.code())),
            })
            .collect();
        fields.push(field(
            "sport",
            &say("tournamentList.filter.sport"),
            &options(
                &[sports],
                &say("tournamentList.filter.anySport"),
                asked.chose.sport.as_deref(),
            ),
        ));
    }
    let notice = if asked.chose.region.is_some() && shown < FEW_TO_SHOW {
        format!(
            r#"
          <p class="notice tournament-filter-notice">{}</p>"#,
            escape(&say("tournamentList.filter.noRegionsBefore"))
        )
    } else {
        String::new()
    };
    format!(
        r#"          <form class="tournament-filter" method="get" action="{}">
{}
            {}
            {}
            <button type="submit">{}</button>
          </form>{}{TO_FOLLOWS_FROM}{notice}"#,
        escape(&asked.path),
        fields.join("\n"),
        day_field(
            "from",
            &say("tournamentList.filter.from"),
            carried(asked, "from").as_deref()
        ),
        day_field(
            "to",
            &say("tournamentList.filter.to"),
            carried(asked, "to").as_deref()
        ),
        escape(&say("tournamentList.filter.submit")),
        regions_follow_country(
            &say("tournamentList.filter.region"),
            &say("tournamentList.filter.anyRegion")
        ),
    )
}

// The years -----------------------------------------------------------------------------------

// What the years are fitted to the window by, with no scripting to measure anything: every tab is
// as wide as every other, since every year is four digits, and so is the drop-down list, so how
// many fit beside it is known from the width of the bar alone. The site's stylesheet shows the
// newest alone, and these rules show each further one once the bar is wide enough for it and the
// drop-down list, and all of them once it is wide enough for them without. Written here rather than
// in the stylesheet because the last rule depends on how many years there are. In rem, as the
// stylesheet sizes each tab, and with a tenth of one spare, since the bar's own inset is a pixel
// more than a whole number of them. In hundredths of a rem, so that they add up exactly.
const TAB: u32 = 475;
const GAP: u32 = 50;
const EARLIER: u32 = 1200;
const INSETS: u32 = 2 * 150 + 10;

// `hundredths` of a rem, written with no trailing noughts.
fn rem(hundredths: u32) -> String {
    let (whole, part) = (hundredths / 100, hundredths % 100);
    match part {
        0 => format!("{whole}rem"),
        part if part % 10 == 0 => format!("{whole}.{}rem", part / 10),
        part => format!("{whole}.{part:02}rem"),
    }
}

// The rules that fit `count` years to the window, for the page's styles.
fn years_fitted(count: u32) -> String {
    let mut rules: Vec<String> = (2..count)
        .map(|at| {
            format!(
                r"      @container years (min-width: {}) {{
        .years-fitted .year-tab:nth-child({at}) {{ display: flex; }}
        .years-fitted .years-earlier-list li:nth-child({at}) {{ display: none; }}
      }}",
                rem(at * (TAB + GAP) + EARLIER + INSETS)
            )
        })
        .collect();
    rules.push(format!(
        r"      @container years (min-width: {}) {{
        .years-fitted .year-tab {{ display: flex; }}
        .years-fitted .years-earlier {{ display: none; }}
      }}",
        rem(count * TAB + count.saturating_sub(1) * GAP + INSETS)
    ));
    rules.join("\n")
}

// The years as the secondary navigation, the newest first, with `chosen` marked where it is among
// them, each leading where `leads_to` says. Every year is a tab, and in the drop-down list as well,
// and the page's rules show each in one or the other, so the year chosen is marked in both. With no
// scripting the drop-down list is a disclosure of links rather than a list to choose from, which
// needs a script to go anywhere.
fn years_bar(
    years: &[i32],
    speaking: &Speaking<'_>,
    chosen: Option<i32>,
    leads_to: &dyn Fn(i32) -> String,
) -> String {
    let nothing = HashMap::new();
    let links: Vec<String> = years
        .iter()
        .map(|year| {
            format!(
                r#"<a href="{}"{}>{year}</a>"#,
                escape(&leads_to(*year)),
                if Some(*year) == chosen {
                    r#" aria-current="page""#
                } else {
                    ""
                }
            )
        })
        .collect();
    let tabs = links
        .iter()
        .map(|link| format!(r#"            <li class="year-tab">{link}</li>"#))
        .collect::<Vec<_>>()
        .join("\n");
    let listed = links
        .iter()
        .map(|link| format!("                  <li>{link}</li>"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"
    <nav class="site-sections years" aria-label="{}">
      <div class="page">
        <div class="years-row years-fitted">
          <ul>
{tabs}
            <li class="years-earlier">
              <details class="years-earlier-list">
                <summary>{}</summary>
                <ul>
{listed}
                </ul>
              </details>
            </li>
          </ul>
        </div>
      </div>
    </nav>"#,
        escape(&speaking.say("years.label", &nothing)),
        escape(&speaking.say("years.earlier", &nothing)),
    )
}

/// The years as the page's shell carries them, its secondary navigation and the rules that fit
/// it, or nothing where there are none, with `chosen` marked where it is among them. Each year
/// leads where `leads_to` says.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn years_of(
    years: &[i32],
    speaking: &Speaking<'_>,
    chosen: Option<i32>,
    leads_to: &dyn Fn(i32) -> String,
) -> Option<(String, String)> {
    if years.is_empty() {
        return None;
    }
    let count = u32::try_from(years.len()).unwrap_or(u32::MAX);
    Some((
        years_bar(years, speaking, chosen, leads_to),
        years_fitted(count),
    ))
}

// Sending the page ---------------------------------------------------------------------------

// The kinds of refusal that are a filter that cannot be: the operations' own, and the filter's and
// what it is made of. Named, rather than every refusal taken, since the database being out of
// reach is a refusal too, and that is the site's to answer as it answers every page.
const THE_FILTERS_KINDS: &[&str] = &[
    "RecentResults",
    "UpcomingTournaments",
    "TournamentYears",
    "TournamentsInYear",
    "TournamentsInDays",
    "TournamentFilter",
    "Website",
    "Sport",
    "Country",
    "Region",
];

/// The code a filter that cannot be was refused with, or nothing where `failure` is not that: a
/// filter that cannot be is the reader's mistake, as a request that breaks its rules is (errors.rs).
#[must_use]
pub fn refused_with(failure: &Failure) -> Option<&'static str> {
    let code = failure.downcast_ref::<Refused>()?.code();
    let (kind, _) = code.split_once('.')?;
    THE_FILTERS_KINDS.contains(&kind).then_some(code)
}

/// What varies between the pages of lists in the shell they are drawn in.
#[derive(Debug)]
pub struct Page<'a> {
    /// The title.
    pub title: &'a str,
    /// What the page is, for whatever describes it to a reader before they open it, where it says.
    pub description: Option<&'a str>,
    /// Where in the primary navigation the page is, if anywhere.
    pub current_path: Option<&'a str>,
    /// The page's address, as it was asked for.
    pub path: &'a str,
    /// The years, and the rules that fit them, where there are any.
    pub years: Option<&'a (String, String)>,
}

/// `body` drawn in the shell, as `page` says, for the request with `extensions`.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn drawn(pages: &PublicPages, extensions: &Extensions, page: &Page<'_>, body: &str) -> String {
    render(
        &pages.assets,
        &Shell {
            title: page.title,
            description: page.description,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: page.years.map(|(bar, _)| bar.as_str()),
            styles: page.years.map(|(_, rules)| rules.as_str()),
            current_path: page.current_path,
            this_year: crate::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: page.path,
            frame: Frame::Panel,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    )
}

// A page is drawn from the reader's cookies and the languages their browser asks for, so it is
// sent with what every other page is sent with: a cache that kept one would hand the next reader a
// page saying they are somebody.
fn as_a_page(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    headers.insert(VARY, HeaderValue::from_static("Cookie, Accept-Language"));
    response
}

/// The page saying the reader's filter was refused with `code`, drawn as `page` says, in the
/// reader's language, with the code for whatever reads the page rather than looks at it.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn sent_refused(
    pages: &PublicPages,
    extensions: &Extensions,
    page: &Page<'_>,
    code: &str,
) -> Response {
    tracing::info!(details = %serde_json::json!({ "code": code }), "Request refused");
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let body = format!(
        r#"          <h1>{}</h1>
          <p class="page-refused" data-refused="{}">{}</p>
          <p><a href="/">{}</a></p>"#,
        escape(&speaking.say("errors.refused", &nothing)),
        escape(code),
        escape(&speaking.say("errors.refusedDetail", &nothing)),
        escape(&speaking.say(
            "errors.backHome",
            &HashMap::from([("siteName", site_name_of(extensions))])
        )),
    );
    let refused = Page {
        years: None,
        ..*page
    };
    as_a_page(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            drawn(pages, extensions, &refused, &body),
        )
            .into_response(),
    )
}

/// What a part of a page fetched alone, as a year's month is, says where the reader's filter was
/// refused with `code`: the reason and nothing round it, for the page that asked to show in its
/// place, with the code for whatever reads it rather than looks at it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn sent_refused_alone(speaking: &Speaking<'_>, code: &str) -> Response {
    tracing::info!(details = %serde_json::json!({ "code": code }), "Request refused");
    let nothing = HashMap::new();
    as_a_page(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            format!(
                r#"<p class="page-refused" data-refused="{}">{}</p>"#,
                escape(code),
                escape(&speaking.say("errors.refusedDetail", &nothing)),
            ),
        )
            .into_response(),
    )
}

// An If-None-Match may carry several tags, and a weak validator's W/ prefix says only how the tag
// was derived, not which entity it names.
fn matches(header: Option<&HeaderValue>, etag: &str) -> bool {
    header
        .and_then(|header| header.to_str().ok())
        .is_some_and(|header| {
            header.split(',').any(|candidate| {
                let candidate = candidate.trim();
                let candidate = candidate.strip_prefix("W/").unwrap_or(candidate);
                candidate == "*" || candidate == etag
            })
        })
}

/// `html`, tagged by what it is so that a page unchanged is not sent again to a request that
/// carried `headers` saying it has it.
#[must_use]
pub fn sent_page(headers: &HeaderMap, html: String) -> Response {
    let digest = URL_SAFE_NO_PAD.encode(Sha256::digest(html.as_bytes()));
    let etag = format!("\"{}\"", &digest[..27]);
    let response = if matches(headers.get(IF_NONE_MATCH), &etag) {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        (
            StatusCode::OK,
            [(CONTENT_TYPE, "text/html; charset=utf-8")],
            html,
        )
            .into_response()
    };
    let mut response = as_a_page(response);
    if let Ok(etag) = HeaderValue::from_str(&etag) {
        response.headers_mut().insert(ETAG, etag);
    }
    response
}
