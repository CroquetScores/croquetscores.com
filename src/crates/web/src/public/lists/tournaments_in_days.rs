//! The page of the tournaments starting from one day to another, which the From and To of the
//! filter on the home page, a year's and a sport's open (`tournaments_in_days.feature`). It is a
//! table as a year's month is, filtered by the country, region and sport the reader chose, a
//! hundred to a page, with the years there are tournaments in as the secondary navigation and none
//! marked, since a range is not a year.
//!
//! Paging is by links, as sorting is, so it needs no scripting and the page a reader is on is in
//! the address. The sorting is of the whole range, which the application answers a page of at a
//! time, so the first page holds the first of what the reader sorted by.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::Uri;
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::websites::tournaments_in_days::{
    TournamentsInDays, TournamentsPage, TournamentsSorting,
};
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::public::lists::tournament_lists::{
    Asked, Column, DAYS_PATH, Listing, Order, Page, Sorting, asked_of, carried, carrying,
    chosen_of, drawn, filter, one_of, redirected, refused_with, sent_page, sent_refused,
    settled_when_pressed, sorting_read, table, years_of,
};
use crate::public::{PublicPages, fields_of};
use crate::readers::remembered_sorting::{set_in, written_as_a_query};
use crate::serving::assets::Assets;
use crate::serving::errors::Failed;
use crate::serving::site::website_of;
use crate::writing::dates::day_written;
use crate::writing::escape::escape;

// The page's one list, by the name its sorting is kept under in its address, and what the page's
// sorting and filter are remembered as.
const TABLE: &str = "tournaments";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_tournaments_in_days_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        DAYS_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                let (parts, _) = request.into_parts();
                tournaments_in_days(&pages, &mediator, &parts).await
            },
        ),
    )
}

// The page is a number written as the address gives it. Anything that is not a whole number is
// let through as it is, as a number that is no page, for the application to refuse, rather than
// turned into the first page, which would hide the reader's mistake.
fn page_of(fields: &[(String, String)]) -> f64 {
    one_of(fields, "page").map_or(1.0, |written| number_of(&written))
}

// What JavaScript's Number makes of `written`, as the page has always read it, so that the
// addresses that led to it still do: a decimal, an exponent or a hexadecimal, binary or octal
// whole number, with space round it, and Infinity, and anything else not a number. Rust's own
// reading would also take "inf" and "NaN", and none of the prefixed ones.
fn number_of(written: &str) -> f64 {
    let written = written.trim();
    let prefixed = [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ]
    .into_iter()
    .find_map(|(prefix, radix)| written.strip_prefix(prefix).map(|digits| (digits, radix)));
    if let Some((digits, radix)) = prefixed {
        #[expect(
            clippy::cast_precision_loss,
            reason = "past the largest whole number a double holds exactly, a page is refused all \
                      the same, so a number too long to read is as good as none"
        )]
        return u64::from_str_radix(digits, radix).map_or(f64::NAN, |number| number as f64);
    }
    let unsigned = written.trim_start_matches(['+', '-']);
    if unsigned == "Infinity" {
        return if written.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let is_decimal = unsigned.chars().all(|character| {
        character.is_ascii_digit() || matches!(character, '.' | 'e' | 'E' | '+' | '-')
    });
    if is_decimal {
        written.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

// The address of this page, as asked, at page `page`. The days and the filter are written first,
// as the address gave them, and the page last; the first page is the address without one.
fn address_at(address: &Uri, page: usize) -> String {
    let mut said: Vec<(String, String)> = fields_of(address)
        .into_iter()
        .filter(|(name, _)| name != "page")
        .collect();
    if page > 1 {
        set_in(&mut said, "page", &page.to_string());
    }
    let written = written_as_a_query(&said);
    if written.is_empty() {
        address.path().to_owned()
    } else {
        format!("{}?{written}", address.path())
    }
}

// What the address says, then what the device remembers: the whole range is sorted by it before
// it is cut into pages. Nothing sorts it by the order it begins in, which is the one the table is
// marked with.
fn sorting_of(asked: &Asked) -> Option<Sorting> {
    let in_address = asked
        .sorting
        .iter()
        .find(|(table, _)| table == TABLE)
        .and_then(|(_, written)| written.as_deref());
    sorting_read(in_address)
        .or_else(|| sorting_read(asked.remembered.get(TABLE).map(String::as_str)))
}

// What the page is headed: the days it lists, said only once they are known to be days, which the
// application has checked. A From alone has no last day to say, and a To alone was refused before
// this is asked.
fn heading_of(
    speaking: &Speaking<'_>,
    from: Option<&str>,
    to: Option<&str>,
    heading_all: &str,
) -> String {
    let language = speaking.language.tag;
    let written = |day: &str| {
        format!(
            "{} {}",
            day_written(day, language),
            day.get(..4).unwrap_or_default()
        )
    };
    match (from, to) {
        (None, _) => heading_all.to_owned(),
        (Some(from), None) => speaking.say(
            "tournamentsInDays.headingFrom",
            &HashMap::from([("from", written(from).as_str())]),
        ),
        (Some(from), Some(to)) => speaking.say(
            "tournamentsInDays.heading",
            &HashMap::from([
                ("from", written(from).as_str()),
                ("to", written(to).as_str()),
            ]),
        ),
    }
}

// The filter, and the table of the page's tournaments beneath it, each with its year, since the
// days asked for can run across several.
fn body_of(
    assets: &Assets,
    website: Website,
    asked: &Asked,
    speaking: &Speaking<'_>,
    answered: &TournamentsPage,
    heading: &str,
    turning: &str,
) -> String {
    format!(
        "{}\n{}",
        filter(website, asked, speaking, answered.total),
        table(
            &Listing {
                table: TABLE,
                heading,
                named_by: None,
                none: &speaking.say("tournamentsInDays.none", &HashMap::new()),
                listed: &answered.tournaments,
                sorted_at_first: Some(Sorting {
                    column: Column::Date,
                    order: Order::Up,
                }),
                with_year: true,
                this_year: None,
                unsorted: false,
                removed_at: None,
                after: turning,
            },
            asked,
            speaking,
            assets,
        ),
    )
}

async fn tournaments_in_days(
    pages: &PublicPages,
    mediator: &Mediator,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let fields = fields_of(address);
    let website = website_of(extensions);
    if let Some(sent) =
        settled_when_pressed(&fields, address, headers, website, TABLE, &[TABLE], true)
    {
        return Ok(sent);
    }
    let speaking = speaking_of(extensions);
    let asked = carrying(
        asked_of(&fields, headers, website, DAYS_PATH, TABLE, &[TABLE], true),
        &fields,
        &["from", "to"],
    );
    let (from, to) = (carried(&asked, "from"), carried(&asked, "to"));
    let language = speaking.language.tag;
    let heading_all = speaking.say("tournamentsInDays.headingAll", &HashMap::new());
    let path = address
        .path_and_query()
        .map_or(DAYS_PATH, |written| written.as_str());

    let page = page_of(&fields);
    let sorting = sorting_of(&asked);
    let mut chose = chosen_of(&asked);
    chose.first_day.clone_from(&from);
    chose.last_day.clone_from(&to);
    let answered = mediator
        .query(TournamentsInDays {
            website: website.host().to_owned(),
            page,
            chose,
            sorting: sorting.map(|sorting| TournamentsSorting {
                column: sorting.column.written().to_owned(),
                order: sorting.order.written().to_owned(),
            }),
            language: language.to_owned(),
        })
        .await;
    let answered = match answered {
        Ok(answered) => answered,
        Err(failure) => {
            return match refused_with(&failure) {
                Some(code) => Ok(sent_refused(
                    pages,
                    extensions,
                    &Page {
                        title: &heading_all,
                        description: None,
                        current_path: None,
                        path,
                        years: None,
                    },
                    code,
                )),
                None => Err(Failed(failure)),
            };
        }
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the application has refused a page that is not a whole number of at least one, \
                  so the page is one now"
    )]
    let page = page as usize;
    // A reader whose list shrank under a link they kept is sent to where the list now ends, not
    // shown a page with nothing on it.
    if page > answered.last_page {
        return Ok(redirected(&address_at(address, answered.last_page)));
    }
    let years = mediator
        .query(TournamentYears {
            website: website.host().to_owned(),
            sport: None,
        })
        .await
        .map_err(Failed)?;
    let heading = heading_of(&speaking, from.as_deref(), to.as_deref(), &heading_all);
    let turning = turning(&speaking, address, page, answered.last_page);
    let bar = years_of(&years, &speaking, None, &|year| format!("/{year}"));
    let body = body_of(
        &pages.assets,
        website,
        &asked,
        &speaking,
        &answered,
        &heading,
        &turning,
    );
    let page = Page {
        title: &heading,
        description: None,
        current_path: None,
        path,
        years: bar.as_ref(),
    };
    Ok(sent_page(headers, drawn(pages, extensions, &page, &body)))
}

// The ways to the page before and the page after, and which page this is, beneath the table, or
// nothing where every tournament is on the one page. The arrows point the way the page turns, and
// are left out of what a screen reader says, since "Previous" says it already.
fn turning(speaking: &Speaking<'_>, address: &Uri, page: usize, last_page: usize) -> String {
    if last_page == 1 {
        return String::new();
    }
    let nothing = HashMap::new();
    let link = |words: &str, at: usize, previous: bool| {
        let href = escape(&address_at(address, at));
        let words = escape(words);
        if previous {
            format!(
                r#"<a rel="prev" href="{href}"><span aria-hidden="true">&lt;&lt;</span> {words}</a>"#
            )
        } else {
            format!(
                r#"<a rel="next" href="{href}">{words} <span aria-hidden="true">&gt;&gt;</span></a>"#
            )
        }
    };
    let (page_written, last_written) = (page.to_string(), last_page.to_string());
    let mut parts = Vec::new();
    if page > 1 {
        parts.push(link(
            &speaking.say("tournamentsInDays.previous", &nothing),
            page - 1,
            true,
        ));
    }
    parts.push(format!(
        r#"<span class="tournament-page">{}</span>"#,
        escape(&speaking.say(
            "tournamentsInDays.page",
            &HashMap::from([
                ("page", page_written.as_str()),
                ("last", last_written.as_str()),
            ]),
        ))
    ));
    if page < last_page {
        parts.push(link(
            &speaking.say("tournamentsInDays.next", &nothing),
            page + 1,
            false,
        ));
    }
    format!(
        r#"
          <p class="tournament-pages">{}</p>"#,
        parts.join(" ")
    )
}
