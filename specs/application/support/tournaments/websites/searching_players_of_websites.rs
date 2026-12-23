//! The step of searching a website for players alone, over the world of the application's features
//! about accounts and tournaments: the search sent through the mediator the application's
//! tournaments are stood up in, with nobody signed in, of the website the request came to. What it
//! found is kept as a search of everything that found only players, so that it is asked about in
//! the same words, by the steps in `support/tournaments/websites/searching.rs`. Only what those
//! steps say of players means anything after it: a tournament or a competition is never found,
//! whatever the website has. Included by the steps of searching a website for players.
use croquetscores_application::operations::tournaments::websites::search_players_of_website::SearchPlayersOfWebsite;
use croquetscores_application::operations::tournaments::websites::searching::SearchFound;
use cucumber::when;

use crate::accounts::Accounts;

/// Searches the website the request came to for players alone, by `text`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// query, as `Mediator::query` says.
#[when(expr = "the players of the website are searched for {string}")]
async fn players_searched_for(world: &mut Accounts, text: String) {
    let outcome = world
        .mediator()
        .query(SearchPlayersOfWebsite {
            website: world.website_asked_from(),
            text,
        })
        .await;
    world.tournaments.search_found = world.answered_or_refused(outcome).map(|found| SearchFound {
        players: found.players,
        more_players: found.more,
        ..SearchFound::default()
    });
}
