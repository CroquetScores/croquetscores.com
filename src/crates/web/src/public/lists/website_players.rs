//! The page of players: a search for the website's players by name and nothing else
//! (`website_players.feature`). It lists nobody before a search is made, since a website that has
//! had tens of thousands of players has a list nobody reads. Its box is a form of its own, sent
//! as any is, so the page needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::websites::search_players_of_website::SearchPlayersOfWebsite;
use croquetscores_application::operations::tournaments::websites::searching::PlayersFound;

use crate::languages::page_words::speaking_of;
use crate::page::layout::{Frame, PageName, Shell, render};
use crate::page::theme::theme_of;
use crate::public::lists::search::{more, named, typed_in};
use crate::public::lists::tournament_lists::sent_page;
use crate::public::{PublicPages, fields_of};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const PLAYERS_PATH: &str = "/players";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_website_players_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PLAYERS_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                let (parts, _) = request.into_parts();
                website_players_page(&pages, &mediator, &parts).await
            },
        ),
    )
}

async fn website_players_page(
    pages: &PublicPages,
    mediator: &Mediator,
    request: &Parts,
) -> Result<Response, Failed> {
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let typed = typed_in(&fields_of(address), "search");
    let website = website_of(extensions);
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let searched = !typed.trim().is_empty();
    let mut found = if searched {
        mediator
            .query(SearchPlayersOfWebsite {
                website: website.host().to_owned(),
                text: typed.clone(),
            })
            .await
            .map_err(Failed)?
    } else {
        PlayersFound::default()
    };
    // The hundred are chosen with the names that begin with what was typed first, but are listed
    // in alphabetical order, as the feature says and the site's own search lists them, so that a
    // reader looks down one order.
    found
        .players
        .sort_by(|one, other| named(&speaking, &one.name, &other.name));

    let results = if !searched {
        format!(
            r#"          <p class="players-search-prompt">{}</p>"#,
            escape(&say("players.search.prompt"))
        )
    } else if found.players.is_empty() {
        format!(
            r#"          <p class="players-search-none">{}</p>"#,
            escape(&say("players.search.none"))
        )
    } else {
        format!(
            r#"          <ul class="players-search-found">
{}
          </ul>{}"#,
            found
                .players
                .iter()
                .map(|each| format!(
                    r#"            <li class="player"><a class="player-name" href="/{}">{}</a></li>"#,
                    escape(&each.address),
                    escape(&each.name)
                ))
                .collect::<Vec<_>>()
                .join("\n"),
            more(&speaking, found.players.len(), found.more, "          "),
        )
    };
    let label = escape(&say("players.search.label"));
    let heading = say("tournament.players");
    let body = format!(
        r#"          <form class="players-search" role="search" action="{PLAYERS_PATH}" method="get">
            <input type="search" name="search" aria-label="{label}" value="{}" />
            <button type="submit">{label}</button>
          </form>
          <h2 class="players-search-heading">{}</h2>
{results}"#,
        escape(&typed),
        escape(&heading),
    );

    let path = address
        .path_and_query()
        .map_or(PLAYERS_PATH, |written| written.as_str());
    let html = render(
        &pages.assets,
        &Shell {
            title: &heading,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(PLAYERS_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: Some(PageName {
                name: &heading,
                href: PLAYERS_PATH,
            }),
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
