//! A player's page: at `/players` followed by their slug, the tournaments they have played in, once
//! each, with the days each runs and leading to their own page in it (`website_player.feature`).
//! The headings sort the table, from links of the page's own, so that it needs no scripting.

use std::collections::HashMap;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::websites::player_of_website::PlayerOfWebsite;
use croquetscores_application::operations::tournaments::websites::searching::{
    PlayerOfWebsiteFound, TournamentOfPlayer,
};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::{by_name, folded_for_search};
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::lists::search::typed_in;
use crate::public::lists::tournament_lists::{dates_of_any_year, sent_page};
use crate::public::lists::website_players::PLAYERS_PATH;
use crate::public::{PublicPages, fields_of};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::readers::remembered_sorting::{
    FORGET, KEEP, Sortable, remembered_of, settle_what_was_pressed,
};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, encode_uri_component, not_there};
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is, the player's slug last.
pub const PLAYER_PATH: &str = "/players/{slug}";

// The table is remembered as `tournament-asc`, the column and then the way, under the page's name
// and the list's.
const PAGE: &str = "player";
const LIST: &str = "tournaments";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    Date,
    Tournament,
}

// What refuses to be read as a column the table is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NotAColumn;

impl fmt::Display for NotAColumn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a column a player's tournaments are sorted by")
    }
}

impl std::error::Error for NotAColumn {}

impl FromStr for Column {
    type Err = NotAColumn;

    // The column as the address and the cookie write it.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        match written {
            "date" => Ok(Self::Date),
            "tournament" => Ok(Self::Tournament),
            _ => Err(NotAColumn),
        }
    }
}

impl Column {
    fn written(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Tournament => "tournament",
        }
    }

    // The way it is sorted when it is pressed and the table was not sorted by it: names from A to
    // Z, and dates with the most recent first, which is the order a player's tournaments are read
    // in.
    fn first_order(self) -> Order {
        match self {
            Self::Date => Order::Down,
            Self::Tournament => Order::Up,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Up,
    Down,
}

impl FromStr for Order {
    type Err = Infallible;

    // The order as the address and the cookie write it. An order that is not one is ascending, as
    // the page has always taken it, so nothing is refused.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        Ok(if written == "desc" {
            Self::Down
        } else {
            Self::Up
        })
    }
}

impl Order {
    fn written(self) -> &'static str {
        match self {
            Self::Up => "asc",
            Self::Down => "desc",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    fn aria_sort(self) -> &'static str {
        match self {
            Self::Up => "ascending",
            Self::Down => "descending",
        }
    }

    // Drawn as words would be, so that it takes the colour of the heading it is in, and hidden
    // from a screen reader, which is told by the heading itself.
    fn arrow(self) -> &'static str {
        match self {
            Self::Up => "↑",
            Self::Down => "↓",
        }
    }
}

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_website_player_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PLAYER_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  slug: Result<Path<String>, PathRejection>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                // An address whose escapes are no text is no slug either, and is not there.
                let Ok(Path(slug)) = slug else {
                    return Ok(not_there());
                };
                let (parts, _) = request.into_parts();
                website_player_page(&pages, &mediator, &slug, requested_at, &parts).await
            },
        ),
    )
}

// How the table was remembered, where it was remembered as a sorting the page has. Read by its
// first two parts, so that what follows them is let be.
fn remembered_sorting_of(written: Option<&String>) -> Option<(Column, Order)> {
    let mut parts = written?.split('-');
    let (column, order) = (parts.next()?, parts.next()?);
    let column = column.parse::<Column>().ok()?;
    match order {
        "asc" => Some((column, Order::Up)),
        "desc" => Some((column, Order::Down)),
        _ => None,
    }
}

// Alike in what it is sorted by, a row keeps the place it was in, which is the most recently
// started first. Names are compared folded, so that their case and accents are set aside.
fn sorted_by(
    mut rows: Vec<TournamentOfPlayer>,
    column: Column,
    order: Order,
) -> Vec<TournamentOfPlayer> {
    rows.sort_by(|one, other| {
        let by = match column {
            Column::Tournament => by_name(
                &folded_for_search(&one.name),
                &folded_for_search(&other.name),
            ),
            Column::Date => one
                .starts
                .cmp(&other.starts)
                .then_with(|| one.finishes.cmp(&other.finishes)),
        };
        if order == Order::Up { by } else { by.reverse() }
    });
    rows
}

// The heading over `of`, the table being sorted by `column` in `order`. Pressing the heading the
// table is sorted by sorts it the other way, and any other sorts it the way that column is first
// sorted.
fn heading_of(here: &str, (column, order): (Column, Order), of: Column, words: &str) -> String {
    let now = of == column;
    let next = if now { order.other() } else { of.first_order() };
    format!(
        r#"<th scope="col"{}><a href="{}">{}{}</a></th>"#,
        if now {
            format!(r#" aria-sort="{}""#, order.aria_sort())
        } else {
            String::new()
        },
        escape(&format!(
            "{here}?sort={}&order={}&{KEEP}={LIST}",
            of.written(),
            next.written()
        )),
        if now {
            format!(
                r#"<span class="sort-arrow" aria-hidden="true">{}</span>"#,
                order.arrow()
            )
        } else {
            String::new()
        },
        escape(words),
    )
}

// A row leads to the player's own page in the tournament, not to the tournament's. Its dates are
// those of a tournament of any year, `this_year` marked (tournament_lists.rs).
fn row_shown(row: &TournamentOfPlayer, speaking: &Speaking<'_>, this_year: &str) -> String {
    format!(
        r#"            <tr{}><td class="tournament-dates">{}</td><td><a href="/{}">{}</a></td></tr>"#,
        if row.national || row.international {
            " data-bold"
        } else {
            ""
        },
        dates_of_any_year(&row.starts, &row.finishes, speaking.language.tag, this_year),
        escape(&row.player_address),
        escape(&row.name),
    )
}

// The player the website has at `slug`, or nothing where it has none, which is a page that is not
// there.
async fn player_of(
    mediator: &Mediator,
    website: Website,
    slug: &str,
) -> Result<Option<PlayerOfWebsiteFound>, Failed> {
    match mediator
        .query(PlayerOfWebsite {
            website: website.host().to_owned(),
            slug: slug.to_owned(),
        })
        .await
    {
        Ok(asked) => Ok(Some(asked)),
        Err(failure)
            if failure.downcast_ref::<Refused>().map(Refused::code)
                == Some("PlayerOfWebsite.NoSuchPlayer") =>
        {
            Ok(None)
        }
        Err(failure) => Err(Failed(failure)),
    }
}

// The way back to the order the table begins in, offered only where the device remembers another.
fn usual_order(here: &str, remembered: bool, speaking: &Speaking<'_>) -> String {
    if remembered {
        format!(
            r#"
          <p class="tournament-list-usual"><a href="{}">{}</a></p>"#,
            escape(&format!("{here}?{FORGET}={LIST}")),
            escape(&speaking.say("tournamentList.usualOrder", &HashMap::new())),
        )
    } else {
        String::new()
    }
}

async fn website_player_page(
    pages: &PublicPages,
    mediator: &Mediator,
    slug: &str,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let website = website_of(extensions);
    // A slug is the same in any case, since a link that is typed or shared is not always written
    // as the slug is.
    let slug = slug.to_lowercase();
    let Some(asked) = player_of(mediator, website, &slug).await? else {
        return Ok(not_there());
    };

    let fields = fields_of(address);
    let chosen = typed_in(&fields, "sort").parse::<Column>().ok();
    let Ok(order_asked) = typed_in(&fields, "order").parse::<Order>();
    let sortable = Sortable {
        name: LIST.to_owned(),
        parameters: vec!["sort".to_owned(), "order".to_owned()],
        written: chosen.map(|column| format!("{}-{}", column.written(), order_asked.written())),
    };
    if let Some(settled) =
        settle_what_was_pressed(&fields, address, headers, PAGE, &[sortable], Vec::new())
    {
        return Ok(settled);
    }
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);

    // Sorted only by what the page has to sort by, as the address says, and failing that as the
    // reader's device remembers. Anything else is the order the page begins with, the most
    // recently started first, which is the dates from the newest, and is not a page that is not
    // there.
    let remembered = remembered_sorting_of(remembered_of(headers, PAGE).get(LIST));
    let (column, order) = match (chosen, remembered) {
        (Some(column), _) => (column, order_asked),
        (None, Some(remembered)) => remembered,
        (None, None) => (Column::Date, Column::Date.first_order()),
    };
    let rows = sorted_by(asked.tournaments, column, order);

    let here = format!("{PLAYERS_PATH}/{}", encode_uri_component(&slug));
    // This year by the server's clock, in UTC, as the year of a tournament's address is.
    let this_year = requested_at.moment().utc_year().to_string();
    let lines = rows
        .iter()
        .map(|row| row_shown(row, &speaking, &this_year))
        .collect::<Vec<_>>()
        .join("\n");
    let usual = usual_order(&here, remembered.is_some(), &speaking);
    let body = format!(
        r#"          <h1>{}</h1>
          <table class="player-tournaments">
            <thead>
              <tr>{}{}</tr>
            </thead>
            <tbody>
{lines}
            </tbody>
          </table>{usual}"#,
        escape(&asked.name),
        heading_of(
            &here,
            (column, order),
            Column::Date,
            &say("tournamentList.column.date")
        ),
        heading_of(
            &here,
            (column, order),
            Column::Tournament,
            &say("websitePlayer.tournament")
        ),
    );

    let path = address
        .path_and_query()
        .map_or(PLAYERS_PATH, |written| written.as_str());
    let html = render(
        &pages.assets,
        &Shell {
            title: &asked.name,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            // Of the players, as the page of them is, so that the navigation says where a reader
            // is.
            current_path: Some(PLAYERS_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website.is_try(),
            path,
            frame: Frame::Panel,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    Ok(sent_page(headers, html))
}
