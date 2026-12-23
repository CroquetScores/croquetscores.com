//! What the tournaments of a website are called, for the form that creates a tournament to suggest
//! a name from (`tournament_names_of_website.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite;

/// What the tournaments of the website being read are called now, each name once and in the order
/// of the names, none archived, since no list of a website's tournaments has one. For anybody who
/// may create a tournament, but the names are those of the website's public pages, so it names
/// nobody.
#[derive(Debug)]
pub struct TournamentNamesOfWebsite {
    /// The website being read, by its host.
    pub website: String,
}

impl Query for TournamentNamesOfWebsite {
    type Answer = Vec<String>;
}

/// What asking for the names of a website's tournaments is done by, as the read model keeps them.
pub struct TournamentNamesOfWebsiteHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentNamesOfWebsiteHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentNamesOfWebsiteHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentNamesOfWebsiteHandler {
    /// Asking `by_website` for the names.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

#[async_trait]
impl QueryHandler for TournamentNamesOfWebsiteHandler {
    type Query = TournamentNamesOfWebsite;

    async fn handle(&self, query: &TournamentNamesOfWebsite) -> Result<Vec<String>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        self.by_website.names_of(website).await
    }
}
