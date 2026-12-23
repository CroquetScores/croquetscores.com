//! The home page: the recent results and the upcoming tournaments, each a table that can be sorted
//! by any of its columns, both narrowed together by a country, a region of it and a sport, and the
//! years there are tournaments in as the secondary navigation (`lists/home/`). How each list is
//! drawn, narrowed and sorted is shared with the pages that list tournaments
//! (`tournament_lists.rs`).
//!
//! Above the filter are the tournaments the reader's device visited lately, which the filter does
//! not narrow (`visited_tournaments.feature`, `visited_tournaments.rs`). Each can be removed from
//! that list by a form posted to the page's own address, which sends the reader back to it, so
//! that removing one works with no scripting and leaves the reader where they were, filter and
//! sorting alike. Above them is the alert
//! that there is something new in the help for everybody, where the reader is to be told of it
//! (`whats_new.feature`, `alerts/whats_new.rs`).
//!
//! The page leads to a year's tournaments, from the years and from "All tournaments in" each year
//! the upcoming tournaments start in (year.feature), and to the tournaments between the days
//! chosen in the filter (`tournaments_in_days.feature`). Each answers as an address that is not
//! there until its feature brings it.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::websites::recent_results::RecentResults;
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddresses;
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite;
use croquetscores_application::operations::tournaments::websites::upcoming_tournaments::UpcomingTournaments;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use serde_json::Value;
use url::form_urlencoded;

use crate::alerts::whats_new::{AlertKind, release_of, whats_new_alert};
use crate::languages::page_words::{Speaking, speaking_of};
use crate::public::lists::tournament_lists::{
    Asked, Listing, Page, Sorting, asked_of, chosen_of, drawn, filter, keeping_filter,
    refused_with, send_to_days_chosen, sent_page, sent_refused, settled_when_pressed, table,
    years_of,
};
use crate::public::lists::tournament_lists::{Column, Order};
use crate::public::{PublicPages, fields_of};
use crate::readers::visited_tournaments::{visit_forgotten, visited_of};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::Assets;
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const HOME_PATH: &str = "/";

// The page's lists, by the names their sorting is kept under in its address.
const TABLES: [&str; 2] = ["recent", "upcoming"];

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_home_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        HOME_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                let (parts, _) = request.into_parts();
                home_page(&pages, &mediator, requested_at, &parts).await
            },
        )
        .post(remove_visited),
    )
}

// Removes the tournament the form names from those the device visited, and sends the reader back
// to the page with GET, so that the back button does not offer to post it again. A post from
// another site is refused before it gets here, by the guard over every route
// (`requests/cross_site.rs`), since otherwise a page elsewhere could empty a reader's list. A form
// whose fields say anything but one address is taken as naming none, and changes nothing, but is
// not refused: the list is the reader's own. A body that is no form the site reads is refused as
// every route refuses one (`requests/body.rs`), since no page of the site sends it.
async fn remove_visited(address: Uri, headers: HeaderMap, body: Body) -> Result<Response, Failed> {
    let said = said_in(&headers, body).await?;
    let removed = said
        .get("remove")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let cookie = HeaderValue::from_str(&visit_forgotten(&headers, removed))
        .expect("The cookie's value is encoded, which a header can hold.");
    let back = HeaderValue::from_str(&home_with_query_of(&address))
        .unwrap_or(HeaderValue::from_static(HOME_PATH));
    Ok((
        StatusCode::SEE_OTHER,
        [(LOCATION, back), (SET_COOKIE, cookie)],
    )
        .into_response())
}

// The home page, with the query `address` was posted with: the filter and the sorting the reader
// had. Made again from the fields rather than echoing what was asked, so that nothing but the home
// page can come of it, whatever the address says.
fn home_with_query_of(address: &Uri) -> String {
    let fields = fields_of(address);
    if fields.is_empty() {
        return HOME_PATH.to_owned();
    }
    let query = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(&fields)
        .finish();
    format!("{HOME_PATH}?{query}")
}

async fn home_page(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let fields = fields_of(address);
    if let Some(sent) = send_to_days_chosen(&fields, None) {
        return Ok(sent);
    }
    let website = website_of(extensions);
    if let Some(sent) =
        settled_when_pressed(&fields, address, headers, website, "home", &TABLES, true)
    {
        return Ok(sent);
    }
    let speaking = speaking_of(extensions);
    let asked = asked_of(&fields, headers, website, HOME_PATH, "home", &TABLES, true);
    let path = address
        .path_and_query()
        .map_or(HOME_PATH, |written| written.as_str());
    let site_name = site_name_of(extensions);
    let page = Page {
        title: site_name,
        description: None,
        current_path: Some(HOME_PATH),
        path,
        years: None,
    };

    let at = requested_at.moment();
    let (recent, upcoming) = match recent_and_upcoming(mediator, website, at, &asked).await {
        Ok(listed) => listed,
        Err(failure) => {
            return match refused_with(&failure) {
                Some(code) => Ok(sent_refused(pages, extensions, &page, code)),
                None => Err(Failed(failure)),
            };
        }
    };
    // The reader's own, so the filter does not narrow it. Asked of only when there is something to
    // ask, so that a reader who has visited nothing costs the database nothing and is shown no
    // heading over an empty list.
    let addresses = visited_of(headers);
    let visited = if addresses.is_empty() {
        Vec::new()
    } else {
        mediator
            .query(TournamentsAtAddresses {
                website: website.host().to_owned(),
                addresses,
            })
            .await
            .map_err(Failed)?
    };
    let years = mediator
        .query(TournamentYears {
            website: website.host().to_owned(),
            sport: None,
        })
        .await
        .map_err(Failed)?;
    // This year by the server's clock, in UTC, as the year of a tournament's address is.
    let this_year = at.utc_year().to_string();
    let bar = years_of(&years, &speaking, None, &|year| {
        keeping_filter(&asked.in_address, &format!("/{year}"))
    });

    let every = every_shown(&upcoming, &asked, &speaking, &this_year);
    let visited = visited_shown(&visited, &asked, &speaking, &pages.assets, &this_year, path);
    // The alert of what's new for everybody, which the home page is where readers start from.
    let first = speaking.offered.first().map(|first| first.tag);
    let released = release_of(&pages.help, first, AlertKind::Public)
        .await
        .map_err(|failure| Failed(Box::new(failure)))?;
    let alert = whats_new_alert(
        headers,
        &speaking,
        AlertKind::Public,
        released.as_deref(),
        path,
    );
    let body = format!(
        r#"{alert}{visited}{}
          <div class="home-lists">
{}
          </div>"#,
        filter(website, &asked, &speaking, recent.len() + upcoming.len()),
        lists_shown(&recent, &upcoming, &every, &asked, &speaking, &pages.assets),
    );
    // No year is marked, since the home page is not a year.
    let page = Page {
        years: bar.as_ref(),
        ..page
    };
    Ok(sent_page(headers, drawn(pages, extensions, &page, &body)))
}

// The recent results and the tournaments to come, as the reader narrowed them.
async fn recent_and_upcoming(
    mediator: &Mediator,
    website: Website,
    at: ReadOnlyDate,
    asked: &Asked,
) -> Result<(Vec<TournamentOfWebsite>, Vec<TournamentOfWebsite>), Failure> {
    let recent = mediator
        .query(RecentResults {
            website: website.host().to_owned(),
            at,
            chose: chosen_of(asked),
        })
        .await?;
    let upcoming = mediator
        .query(UpcomingTournaments {
            website: website.host().to_owned(),
            at,
            chose: chosen_of(asked),
        })
        .await?;
    Ok((recent, upcoming))
}

// The way to every tournament in each year the tournaments to come start in, which their list ends
// with, for a reader after one further off or long finished. A tournament is listed on the page of
// the year it starts in, so that is the year it leads to rather than this year: from November the
// tournaments to come include next year's, and on the first two days of January one carried over
// from December is listed only on last year's page. The years are those of the tournaments as the
// filter left them, and in order whatever the reader sorted by. With nothing to come there is no
// year to go by, and this year by the server's clock is offered.
fn every_shown(
    upcoming: &[TournamentOfWebsite],
    asked: &Asked,
    speaking: &Speaking<'_>,
    this_year: &str,
) -> String {
    let mut years = upcoming
        .iter()
        .filter_map(|tournament| tournament.starts.get(0..4))
        .collect::<Vec<_>>();
    years.sort_unstable();
    years.dedup();
    if years.is_empty() {
        years.push(this_year);
    }
    let mut every = String::new();
    for year in years {
        // Writing to a String cannot fail.
        let _ = write!(
            every,
            r#"
            <p class="home-every"><a href="{}">{}</a></p>"#,
            escape(&keeping_filter(&asked.in_address, &format!("/{year}"))),
            escape(&speaking.say("home.allTournaments", &HashMap::from([("year", year)]))),
        );
    }
    every
}

// The tournaments the reader has visited, under a heading of their own, or nothing where they
// have visited none.
fn visited_shown(
    visited: &[TournamentOfWebsite],
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
    this_year: &str,
    path: &str,
) -> String {
    if visited.is_empty() {
        String::new()
    } else {
        format!(
            r#"
          <div class="home-visited">
{}
            <p class="home-visited-note">{}</p>
          </div>
"#,
            table(
                &Listing {
                    table: "visited",
                    heading: &speaking.say("home.visitedTournaments", &HashMap::new()),
                    named_by: None,
                    none: "",
                    listed: visited,
                    sorted_at_first: None,
                    // Each can be a different year's.
                    with_year: true,
                    this_year: Some(this_year),
                    unsorted: true,
                    // Posted to the page itself, as it was asked for, so that the reader is sent
                    // back to the filter and the sorting they had.
                    removed_at: Some(path),
                    after: "",
                },
                asked,
                speaking,
                assets,
            ),
            escape(&speaking.say("home.visitedTournaments.note", &HashMap::new())),
        )
    }
}

// The recent results and the tournaments to come, side by side. The first is in the order the
// tournaments were played, which no column shows, and the second from the soonest.
fn lists_shown(
    recent: &[TournamentOfWebsite],
    upcoming: &[TournamentOfWebsite],
    every: &str,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    format!(
        "{}\n{}",
        table(
            &Listing {
                table: "recent",
                heading: &say("home.recentResults"),
                named_by: None,
                none: &say("home.recentResults.none"),
                listed: recent,
                // In the order they were played, which no column shows.
                sorted_at_first: None,
                with_year: false,
                this_year: None,
                unsorted: false,
                removed_at: None,
                after: "",
            },
            asked,
            speaking,
            assets,
        ),
        table(
            &Listing {
                table: "upcoming",
                heading: &say("home.upcomingTournaments"),
                named_by: None,
                none: &say("home.upcomingTournaments.none"),
                listed: upcoming,
                sorted_at_first: Some(Sorting {
                    column: Column::Date,
                    order: Order::Up,
                }),
                with_year: false,
                this_year: None,
                unsorted: false,
                removed_at: None,
                // The way to every tournament in the years these start in, for a reader after one
                // further off or long finished.
                after: every,
            },
            asked,
            speaking,
            assets,
        )
    )
}
