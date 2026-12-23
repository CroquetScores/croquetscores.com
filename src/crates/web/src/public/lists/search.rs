//! The results of searching the website: the tournaments, the players and the competitions whose
//! names the words typed are found in (search.feature). The search box is in the header of every
//! page (layout.rs), a form that is sent as any is, so the page needs no scripting and what was
//! asked is in its address.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::websites::search::Search;
use croquetscores_application::operations::tournaments::websites::searching::{
    SearchFound, TournamentFound,
};
use croquetscores_domain::text::{by_name, by_name_in};
use croquetscores_domain::tournaments::value_objects::countries::Countries;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::layout::{Frame, PageName, Shell, render};
use crate::page::theme::theme_of;
use crate::public::lists::tournament_lists::{
    Column, Order, Sorting, dates_of_any_year, pressed, sent_page, sorted_by, sorting_read,
    sorting_written,
};
use crate::public::{PublicPages, fields_of};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::readers::remembered_sorting::{
    FORGET, KEEP, Sortable, remembered_of, set_in, settle_what_was_pressed, written_as_a_query,
};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const SEARCH_PATH: &str = "/search";

// What the page's sorting is remembered as.
const PAGE: &str = "search";

// The two lists that are tables keep how they are sorted in the address, each under its own name
// and beside what was typed, so that a sorted page can be linked to and is there when it is opened
// again. Their sorting is apart: a reader who sorts the tournaments has said nothing of the
// competitions.
const TABLES: [&str; 2] = ["tournaments", "competitions"];

// Oldest first until a column is pressed, which is the order a reader looking for a tournament by
// its days reads in; alphabetical order was tried first and shows a reader nothing about where in
// time each is.
const FIRST_SORTING: Sorting = Sorting {
    column: Column::Date,
    order: Order::Up,
};

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_search_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        SEARCH_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                let (parts, _) = request.into_parts();
                search_page(&pages, &mediator, requested_at, &parts).await
            },
        ),
    )
}

// What the address gives `name`, as one piece of text, or nothing where it gives none. Given
// twice, it is no text at all.
pub(crate) fn typed_in(fields: &[(String, String)], name: &str) -> String {
    let mut given = fields.iter().filter(|(field, _)| field == name);
    match (given.next(), given.next()) {
        (Some((_, value)), None) => value.clone(),
        _ => String::new(),
    }
}

// A thing found, with the tournament whose days and country it is shown with: its own, or for a
// competition the one it is in.
struct Row<'a> {
    name: &'a str,
    address: &'a str,
    tournament: &'a TournamentFound,
    // The tournament it is in, shown after a competition's name.
    of: Option<&'a TournamentFound>,
    // Whether the row is set in bold: a tournament that is national or international. Never a
    // competition, which is not either of itself.
    bold: bool,
}

// Whether a table is of tournaments or of competitions, which have the tournament they are in
// after their name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Tournament,
    Competition,
}

impl Kind {
    fn written(self) -> &'static str {
        match self {
            Self::Tournament => "tournament",
            Self::Competition => "competition",
        }
    }
}

// What the page knows of the request, which every table is drawn with.
struct Asked<'a> {
    typed: &'a str,
    // How each table's sorting was written in the address, as it was written.
    sortings: Vec<(String, Option<String>)>,
    // How each was last sorted on the reader's device, which sorts it where the address says
    // nothing it can use.
    remembered: HashMap<String, String>,
    // This year by the server's clock, in UTC, as the year of a tournament's address is, which a
    // phone leaves out of the dates (tournament_lists.rs).
    this_year: String,
}

impl Asked<'_> {
    // The page's address with `changed` said of it beside what was typed and the sorting of each
    // table as it was asked.
    fn address_with(&self, changed: &[(&str, &str)]) -> String {
        let mut said = vec![("q".to_owned(), self.typed.to_owned())];
        for (name, value) in &self.sortings {
            if let Some(value) = value {
                set_in(&mut said, name, value);
            }
        }
        for (name, value) in changed {
            set_in(&mut said, name, value);
        }
        format!("{SEARCH_PATH}?{}", written_as_a_query(&said))
    }

    fn sorting_of(&self, table: &str) -> Option<&str> {
        self.sortings
            .iter()
            .find(|(name, _)| name == table)
            .and_then(|(_, written)| written.as_deref())
    }
}

// What was found, each kind under a heading of its own: the tournaments, the competitions and the
// players.
fn results_found(
    pages: &PublicPages,
    speaking: &Speaking<'_>,
    asked: &Asked<'_>,
    found: &SearchFound,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let tournaments: Vec<Row<'_>> = found
        .tournaments
        .iter()
        .map(|each| Row {
            name: &each.tournament.name,
            address: &each.tournament.address,
            tournament: &each.tournament,
            of: None,
            bold: each.national || each.international,
        })
        .collect();
    let competitions: Vec<Row<'_>> = found
        .competitions
        .iter()
        .map(|each| Row {
            name: &each.name,
            address: &each.address,
            tournament: &each.tournament,
            of: Some(&each.tournament),
            bold: false,
        })
        .collect();
    // The hundred are chosen with the names that begin with what was typed first, but are
    // listed in alphabetical order as the other lists are, so that a reader looks down one
    // order.
    let mut players: Vec<_> = found.players.iter().collect();
    players.sort_by(|one, other| named(speaking, &one.name, &other.name));
    let players = if players.is_empty() {
        String::new()
    } else {
        format!(
                r#"          <section class="search-list">
            <h2>{}</h2>
            <ul>
{}
            </ul>{}
          </section>
"#,
                escape(&say("tournament.players")),
                players
                    .iter()
                    .map(|each| format!(
                        r#"              <li class="search-player"><a class="search-name" href="/{}">{}</a></li>"#,
                        escape(&each.address),
                        escape(&each.name)
                    ))
                    .collect::<Vec<_>>()
                    .join("\n"),
                more(speaking, players.len(), found.more_players, "            "),
            )
    };
    [
        table(
            pages,
            speaking,
            asked,
            ("tournaments", &say("search.tournaments")),
            Kind::Tournament,
            &tournaments,
            found.more_tournaments,
        ),
        table(
            pages,
            speaking,
            asked,
            ("competitions", &say("search.competitions")),
            Kind::Competition,
            &competitions,
            found.more_competitions,
        ),
        players,
    ]
    .join("")
}

async fn search_page(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let fields = fields_of(address);
    let sortables: Vec<Sortable> = TABLES
        .iter()
        .map(|table| Sortable {
            name: (*table).to_owned(),
            parameters: vec![(*table).to_owned()],
            written: sorting_read(Some(&typed_in(&fields, table))).map(sorting_written),
        })
        .collect();
    if let Some(settled) =
        settle_what_was_pressed(&fields, address, headers, PAGE, &sortables, Vec::new())
    {
        return Ok(settled);
    }
    let typed = typed_in(&fields, "q");
    let website = website_of(extensions);
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let found = mediator
        .query(Search {
            website: website.host().to_owned(),
            text: typed.clone(),
        })
        .await
        .map_err(Failed)?;
    let searched = !typed.trim().is_empty();
    let none_found =
        found.tournaments.is_empty() && found.players.is_empty() && found.competitions.is_empty();
    // Anything that is not a sorting is taken as none, as it is on the lists of tournaments
    // (tournament_lists.rs).
    let asked = Asked {
        typed: &typed,
        sortings: TABLES
            .iter()
            .map(|table| {
                let written = typed_in(&fields, table);
                (
                    (*table).to_owned(),
                    (!written.is_empty()).then_some(written),
                )
            })
            .collect(),
        remembered: remembered_of(headers, PAGE),
        this_year: requested_at.moment().utc_year().to_string(),
    };

    let results = if !searched {
        String::new()
    } else if none_found {
        format!(
            r#"          <p class="search-none">{}</p>"#,
            escape(&say("search.nothingFound"))
        )
    } else {
        results_found(pages, &speaking, &asked, &found)
    };

    let label = say("search.label");
    let path = address
        .path_and_query()
        .map_or(SEARCH_PATH, |written| written.as_str());
    let html = render(
        &pages.assets,
        &Shell {
            title: &label,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: None,
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: Some(PageName {
                name: &label,
                href: SEARCH_PATH,
            }),
            search_text: Some(&typed),
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website.is_try(),
            path,
            frame: Frame::Panel,
            body: &results,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    Ok(sent_page(headers, html))
}

/// `one` and `other` in the order of the reader's language, or of English where it has none.
///
/// # Panics
///
/// Never in practice: only where `by_name` does, and it says why it does not.
pub(crate) fn named(speaking: &Speaking<'_>, one: &str, other: &str) -> Ordering {
    by_name_in(speaking.language.tag).map_or_else(
        |_| by_name(one, other),
        |in_language| in_language(one, other),
    )
}

/// The blurb beneath the end of a list that was cut, on a line of its own indented by `indent`
/// to sit level with the list, and nothing beneath one that was not.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
pub(crate) fn more(speaking: &Speaking<'_>, items: usize, cut: bool, indent: &str) -> String {
    if !cut {
        return String::new();
    }
    let count = items.to_string();
    format!(
        "\n{indent}<p class=\"search-more\">{}</p>",
        escape(&speaking.say("search.more", &HashMap::from([("count", count.as_str())])))
    )
}

// The flag names its country for a reader who cannot see it. It leads nowhere, since a search is
// not narrowed by country.
fn flag_of(pages: &PublicPages, speaking: &Speaking<'_>, tournament: &TournamentFound) -> String {
    Countries::there_are()
        .find(&tournament.country)
        .map_or_else(String::new, |country| {
            format!(
                r#"<img src="{}" alt="{}" />"#,
                escape(
                    &pages
                        .assets
                        .url(&format!("images/{}", country.flag().relative_path()))
                ),
                escape(&speaking.say(&format!("country.{}", tournament.country), &HashMap::new())),
            )
        })
}

// The sport's code on its colour, as the lists of tournaments show it, and as plainly leading
// nowhere: a search is not narrowed by sport.
fn sport_of(tournament: &TournamentFound) -> String {
    if tournament.sport.is_empty() {
        return String::new();
    }
    format!(
        r#"<span class="sport-code sport-{}">{}</span>"#,
        escape(&tournament.sport),
        escape(&tournament.sport.to_uppercase())
    )
}

// A tournament and a competition are drawn alike, but for the tournament a competition is in.
fn row_shown(
    pages: &PublicPages,
    speaking: &Speaking<'_>,
    this_year: &str,
    kind: Kind,
    row: &Row<'_>,
) -> String {
    format!(
        r#"                <tr class="search-{}"{}>
                  <td class="tournament-dates">{}</td>
                  <td class="tournament-sport">{}</td>
                  <td class="tournament-flag">{}</td>
                  <td><a class="tournament-name search-name" href="/{}">{}</a></td>{}
                </tr>"#,
        kind.written(),
        if row.bold { " data-bold" } else { "" },
        dates_of_any_year(
            &row.tournament.starts,
            &row.tournament.finishes,
            speaking.language.tag,
            this_year
        ),
        sport_of(row.tournament),
        flag_of(pages, speaking, row.tournament),
        escape(row.address),
        escape(row.name),
        row.of.map_or_else(String::new, |of| format!(
            r#"
                  <td><a class="search-of" href="/{}">{}</a></td>"#,
            escape(&of.address),
            escape(&of.name)
        )),
    )
}

// A table of `rows` kept under `name` and headed `heading`, or nothing where there are none, with
// the blurb beneath it where the list was `cut`.
fn table(
    pages: &PublicPages,
    speaking: &Speaking<'_>,
    asked: &Asked<'_>,
    (name, heading): (&str, &str),
    kind: Kind,
    rows: &[Row<'_>],
    cut: bool,
) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let kept = sorting_read(asked.remembered.get(name).map(String::as_str));
    let sorting = sorting_read(asked.sorting_of(name))
        .or(kept)
        .unwrap_or(FIRST_SORTING);
    let headed = |column: Column| {
        let marked = (sorting.column == column).then_some(sorting.order);
        // "keep" tells the server the reader pressed it (remembered_sorting.rs).
        let href = asked.address_with(&[
            (name, &sorting_written(pressed(column, Some(sorting)))),
            (KEEP, name),
        ]);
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
            escape(&say(column.words())),
        )
    };
    // The sports' and the flags' columns between the dates and the names have nothing over them,
    // as they have on the lists of tournaments. A competition's table has the tournament it is in
    // after its name, which is not sorted by.
    let mut headings = vec![
        headed(Column::Date),
        r#"                <td class="tournament-sport"></td>"#.to_owned(),
        r#"                <td class="tournament-flag"></td>"#.to_owned(),
        headed(Column::Name),
    ];
    if kind == Kind::Competition {
        headings.push(format!(
            r#"                <th scope="col">{}</th>"#,
            escape(&say("websitePlayer.tournament"))
        ));
    }
    // Rows of one tournament share its days, so those alike in the date are put in order of their
    // names first, which the stable sort keeps, rather than left in the order the search chose
    // them in. The address settles two of one name, which would otherwise keep that order.
    let mut lines: Vec<&Row<'_>> = rows.iter().collect();
    // Compared as JavaScript compares two strings, by their UTF-16 code units, so that the two
    // sites agree on the order of any two addresses.
    lines.sort_by(|one, other| {
        named(speaking, one.name, other.name)
            .then_with(|| one.address.encode_utf16().cmp(other.address.encode_utf16()))
    });
    let language = speaking.language.tag;
    let lines = sorted_by(&lines, Some(sorting), language, |row| {
        (&row.tournament.starts, row.name)
    })
    .into_iter()
    .map(|row| row_shown(pages, speaking, &asked.this_year, kind, row))
    .collect::<Vec<_>>()
    .join("\n");
    let usual = if kept.is_some() {
        format!(
            r#"
            <p class="tournament-list-usual"><a href="{}">{}</a></p>"#,
            escape(&asked.address_with(&[(FORGET, name)])),
            escape(&say("tournamentList.usualOrder"))
        )
    } else {
        String::new()
    };
    format!(
        r#"          <section class="search-list tournament-list" data-list="{name}" aria-labelledby="{name}-heading">
            <h2 id="{name}-heading">{}</h2>
            <table>
              <thead>
                <tr>
{}
                </tr>
              </thead>
              <tbody>
{lines}
              </tbody>
            </table>{}{usual}
          </section>
"#,
        escape(heading),
        headings.join("\n"),
        more(speaking, rows.len(), cut, "            "),
    )
}
