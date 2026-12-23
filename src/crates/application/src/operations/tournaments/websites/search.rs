//! Searching the website for tournaments, players and competitions (`search.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::searching::{
    MOST_FOUND, SearchByWebsite, SearchFound, words_of_search,
};

/// The tournaments, the players and the competitions of the website being read that the words of
/// `text` are found in. For anybody, so it names nobody.
#[derive(Debug)]
pub struct Search {
    /// The website being read, by its host.
    pub website: String,
    /// What was typed.
    pub text: String,
}

impl Query for Search {
    type Answer = SearchFound;
}

/// What searching a website is done by.
pub struct SearchHandler {
    searched: Arc<dyn SearchByWebsite>,
}

impl std::fmt::Debug for SearchHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SearchHandler")
            .finish_non_exhaustive()
    }
}

impl SearchHandler {
    /// Searching what `searched` keeps.
    #[must_use]
    pub fn new(searched: Arc<dyn SearchByWebsite>) -> Self {
        Self { searched }
    }
}

#[async_trait]
impl QueryHandler for SearchHandler {
    type Query = Search;

    async fn handle(&self, query: &Search) -> Result<SearchFound, Failure> {
        let words = words_of_search(&query.text);
        // Nothing to find by is nothing found, rather than everything, and is answered before the
        // website is read.
        if words.is_empty() {
            return Ok(SearchFound::default());
        }
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        // One after another, not together: a request has one database connection, and a
        // connection runs one statement at a time.
        let tournaments = self
            .searched
            .tournaments(website, &words, MOST_FOUND)
            .await?;
        let players = self.searched.players(website, &words, MOST_FOUND).await?;
        let competitions = self
            .searched
            .competitions(website, &words, MOST_FOUND)
            .await?;
        Ok(SearchFound {
            tournaments: tournaments.found,
            players: players.found,
            competitions: competitions.found,
            more_tournaments: tournaments.more,
            more_players: players.more,
            more_competitions: competitions.more,
        })
    }
}
