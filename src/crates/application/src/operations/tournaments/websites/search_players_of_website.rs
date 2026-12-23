//! Searching the website for players alone (`search_players_of_website.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::searching::{
    MOST_FOUND, PlayersFound, SearchByWebsite, words_of_search,
};

/// The players of the website being read whose names the words of `text` are found in, as the
/// page of players answers a search. For anybody, so it names nobody.
#[derive(Debug)]
pub struct SearchPlayersOfWebsite {
    /// The website being read, by its host.
    pub website: String,
    /// What was typed.
    pub text: String,
}

impl Query for SearchPlayersOfWebsite {
    type Answer = PlayersFound;
}

/// What searching a website for players is done by.
pub struct SearchPlayersOfWebsiteHandler {
    searched: Arc<dyn SearchByWebsite>,
}

impl std::fmt::Debug for SearchPlayersOfWebsiteHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SearchPlayersOfWebsiteHandler")
            .finish_non_exhaustive()
    }
}

impl SearchPlayersOfWebsiteHandler {
    /// Searching what `searched` keeps.
    #[must_use]
    pub fn new(searched: Arc<dyn SearchByWebsite>) -> Self {
        Self { searched }
    }
}

#[async_trait]
impl QueryHandler for SearchPlayersOfWebsiteHandler {
    type Query = SearchPlayersOfWebsite;

    async fn handle(&self, query: &SearchPlayersOfWebsite) -> Result<PlayersFound, Failure> {
        let words = words_of_search(&query.text);
        // Nothing to find by is nobody, rather than everybody, and is answered before the website
        // is read, as a search of everything answers it.
        if words.is_empty() {
            return Ok(PlayersFound::default());
        }
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let found = self.searched.players(website, &words, MOST_FOUND).await?;
        Ok(PlayersFound {
            players: found.found,
            more: found.more,
        })
    }
}
