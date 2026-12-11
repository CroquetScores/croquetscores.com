//! The home page, as `home.ts` is for the TypeScript site: the recent results and the upcoming
//! tournaments, each a table that can be sorted by any of its columns, both narrowed together by a
//! country, a region of it and a sport, and the years there are tournaments in as the secondary
//! navigation (home.feature). How each list is drawn, narrowed and sorted is shared with the pages
//! that list tournaments (tournament_lists.rs).
//!
//! Above the filter are the tournaments the reader's device visited lately, which the filter does
//! not narrow (visitedTournaments.feature, visited_tournaments.rs), and above them the alert that
//! there is something new in the help for everybody, where the reader is to be told of it
//! (whatsNew.feature, whats_new.rs).
//!
//! The page leads to pages the Rust site does not serve yet, each drawn as the TypeScript site
//! draws its link: a year's tournaments, from the years and from "All tournaments in" this year
//! (year.feature), and the tournaments between the days chosen in the filter
//! (tournamentsInDays.feature). Each answers as an address that is not there until its feature
//! brings it.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::recent_results::RecentResults;
use croquetscores_application::operations::tournaments::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::tournaments_at_addresses::TournamentsAtAddresses;
use croquetscores_application::operations::tournaments::upcoming_tournaments::UpcomingTournaments;

use crate::errors::Failed;
use crate::escape::escape;
use crate::language::speaking_of;
use crate::public::tournament_lists::{Column, Order};
use crate::public::tournament_lists::{
    Listing, Page, Sorting, asked_of, chosen_of, drawn, filter, keeping_filter, refused_with,
    send_to_days_chosen, sent_page, sent_refused, settled_when_pressed, table, years_of,
};
use crate::public::{PublicPages, fields_of};
use crate::requested_at::RequestedAt;
use crate::site::{site_name_of, website_of};
use crate::visited_tournaments::visited_of;
use crate::whats_new::{AlertKind, release_of, whats_new_alert};

/// Where the page is.
pub const HOME_PATH: &str = "/";

// The page's lists, by the names their sorting is kept under in its address.
const TABLES: [&str; 2] = ["recent", "upcoming"];

/// The router given, with the page on it.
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
        ),
    )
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
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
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
    let listed: Result<_, Failure> = async {
        let recent = mediator
            .query(RecentResults {
                website: website.host().to_owned(),
                at,
                chose: chosen_of(&asked),
            })
            .await?;
        let upcoming = mediator
            .query(UpcomingTournaments {
                website: website.host().to_owned(),
                at,
                chose: chosen_of(&asked),
            })
            .await?;
        Ok((recent, upcoming))
    }
    .await;
    let (recent, upcoming) = match listed {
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

    let every = format!(
        r#"
            <p class="home-every"><a href="{}">{}</a></p>"#,
        escape(&keeping_filter(&asked.in_address, &format!("/{this_year}"))),
        escape(&speaking.say(
            "home.allTournaments",
            &HashMap::from([("year", this_year.as_str())])
        )),
    );
    let visited = if visited.is_empty() {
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
                    heading: &say("home.visitedTournaments"),
                    named_by: None,
                    none: "",
                    listed: &visited,
                    sorted_at_first: None,
                    // Each can be a different year's.
                    with_year: true,
                    this_year: Some(&this_year),
                    unsorted: true,
                    after: "",
                },
                &asked,
                &speaking,
                &pages.assets,
            ),
            escape(&say("home.visitedTournaments.note")),
        )
    };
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
{}
          </div>"#,
        filter(website, &asked, &speaking, recent.len() + upcoming.len()),
        table(
            &Listing {
                table: "recent",
                heading: &say("home.recentResults"),
                named_by: None,
                none: &say("home.recentResults.none"),
                listed: &recent,
                // In the order they were played, which no column shows.
                sorted_at_first: None,
                with_year: false,
                this_year: None,
                unsorted: false,
                after: "",
            },
            &asked,
            &speaking,
            &pages.assets,
        ),
        table(
            &Listing {
                table: "upcoming",
                heading: &say("home.upcomingTournaments"),
                named_by: None,
                none: &say("home.upcomingTournaments.none"),
                listed: &upcoming,
                sorted_at_first: Some(Sorting {
                    column: Column::Date,
                    order: Order::Up,
                }),
                with_year: false,
                this_year: None,
                unsorted: false,
                // The way to every tournament this year, for a reader after one further off or
                // long finished.
                after: &every,
            },
            &asked,
            &speaking,
            &pages.assets,
        ),
    );
    // No year is marked, since the home page is not a year.
    let page = Page {
        years: bar.as_ref(),
        ..page
    };
    Ok(sent_page(headers, drawn(pages, extensions, &page, &body)))
}
