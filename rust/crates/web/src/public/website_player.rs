//! A player's page, as `websitePlayer.ts` is for the TypeScript site: at `/players` followed by
//! their slug, the tournaments they have played in, once each, with the days each runs and leading
//! to their own page in it (websitePlayer.feature). The headings sort the table, from links of the
//! page's own, so that it needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::player_of_website::PlayerOfWebsite;
use croquetscores_application::operations::tournaments::searching::TournamentOfPlayer;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::{by_name, folded_for_search};

use crate::dates::dated_with_year;
use crate::errors::{Failed, encode_uri_component, not_there};
use crate::escape::escape;
use crate::language::speaking_of;
use crate::layout::{Frame, Shell, render};
use crate::public::search::typed_in;
use crate::public::tournament_lists::sent_page;
use crate::public::website_players::PLAYERS_PATH;
use crate::public::{PublicPages, fields_of};
use crate::reader::{has_password, reader_known, signed_in};
use crate::remembered_sorting::{FORGET, KEEP, Sortable, remembered_of, settle_what_was_pressed};
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;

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

impl Column {
    fn read(written: &str) -> Option<Self> {
        match written {
            "date" => Some(Self::Date),
            "tournament" => Some(Self::Tournament),
            _ => None,
        }
    }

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

impl Order {
    // An order that is not one is ascending, as the page has always taken it.
    fn read(written: &str) -> Self {
        if written == "desc" {
            Self::Down
        } else {
            Self::Up
        }
    }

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
pub fn register_website_player_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PLAYER_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  slug: Result<Path<String>, PathRejection>,
                  request: Request| async move {
                // An address whose escapes are no text is no slug either, and is not there.
                let Ok(Path(slug)) = slug else {
                    return Ok(not_there());
                };
                let (parts, _) = request.into_parts();
                website_player_page(&pages, &mediator, &slug, &parts).await
            },
        ),
    )
}

// How the table was remembered, where it was remembered as a sorting the page has. Read by its
// first two parts, as the TypeScript site reads it, so that what follows them is let be.
fn remembered_sorting_of(written: Option<&String>) -> Option<(Column, Order)> {
    let mut parts = written?.split('-');
    let (column, order) = (parts.next()?, parts.next()?);
    let column = Column::read(column)?;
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

async fn website_player_page(
    pages: &PublicPages,
    mediator: &Mediator,
    slug: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let website = website_of(extensions);
    // A slug is the same in any case, since a link that is typed or shared is not always written
    // as the slug is.
    let slug = slug.to_lowercase();
    let asked = match mediator
        .query(PlayerOfWebsite {
            website: website.host().to_owned(),
            slug: slug.clone(),
        })
        .await
    {
        Ok(asked) => asked,
        // No player the website has at the slug is a page that is not there.
        Err(failure)
            if failure.downcast_ref::<Refused>().map(Refused::code)
                == Some("PlayerOfWebsite.NoSuchPlayer") =>
        {
            return Ok(not_there());
        }
        Err(failure) => return Err(Failed(failure)),
    };

    let fields = fields_of(address);
    let chosen = Column::read(&typed_in(&fields, "sort"));
    let order_asked = Order::read(&typed_in(&fields, "order"));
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
    // Pressing the heading the table is sorted by sorts it the other way, and any other sorts it
    // the way that column is first sorted.
    let heading = |of: Column, words: &str| {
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
    };
    let lines = rows
        .iter()
        .map(|row| {
            format!(
                r#"            <tr{}><td class="tournament-dates">{}</td><td><a href="/{}">{}</a></td></tr>"#,
                if row.national || row.international {
                    " data-bold"
                } else {
                    ""
                },
                escape(&dated_with_year(
                    &row.starts,
                    &row.finishes,
                    speaking.language.tag
                )),
                escape(&row.player_address),
                escape(&row.name),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let usual = if remembered.is_some() {
        format!(
            r#"
          <p class="tournament-list-usual"><a href="{}">{}</a></p>"#,
            escape(&format!("{here}?{FORGET}={LIST}")),
            escape(&say("tournamentList.usualOrder")),
        )
    } else {
        String::new()
    };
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
        heading(Column::Date, &say("tournamentList.column.date")),
        heading(Column::Tournament, &say("websitePlayer.tournament")),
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
            styles: None,
            // Of the players, as the page of them is, so that the navigation says where a reader
            // is.
            current_path: Some(PLAYERS_PATH),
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
