//! What a website's competitions are called, for the dialog that names a competition to suggest
//! from (`competition_names_of_website.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::searching::SearchByWebsite;

/// What the competitions of the website being read are called, each name once and the most used
/// first: those in use in tournaments that are not archived, except any name the tournament
/// `tournament` already has, since another of its competitions with it would be refused
/// (`Tournament.CompetitionNameTaken`). The names are those of the website's public pages, so it
/// names no account.
#[derive(Debug)]
pub struct CompetitionNamesOfWebsite {
    /// The website being read, by its host.
    pub website: String,
    /// The id of the tournament the competition is being named in.
    pub tournament: String,
}

impl Query for CompetitionNamesOfWebsite {
    type Answer = Vec<String>;
}

/// What asking for the names of a website's competitions is done by, as the search of the website
/// keeps them.
pub struct CompetitionNamesOfWebsiteHandler {
    searched: Arc<dyn SearchByWebsite>,
}

impl std::fmt::Debug for CompetitionNamesOfWebsiteHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionNamesOfWebsiteHandler")
            .finish_non_exhaustive()
    }
}

impl CompetitionNamesOfWebsiteHandler {
    /// Asking `searched` for the names.
    #[must_use]
    pub fn new(searched: Arc<dyn SearchByWebsite>) -> Self {
        Self { searched }
    }
}

// The tournament is not looked up: one there is not has no names to leave out, and the names are
// the website's whatever tournament is being named in.
#[async_trait]
impl QueryHandler for CompetitionNamesOfWebsiteHandler {
    type Query = CompetitionNamesOfWebsite;

    async fn handle(&self, query: &CompetitionNamesOfWebsite) -> Result<Vec<String>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        self.searched
            .competition_names_of(website, &query.tournament)
            .await
    }
}
