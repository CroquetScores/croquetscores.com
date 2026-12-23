//! The tournaments with recent results (`recent_results.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite, filter_for,
};

// Counted back from the moment itself rather than from the start of its day, so that a game added
// a week ago this morning is recent this morning and not this afternoon.
const SEVEN_DAYS: i64 = 7 * 24 * 60 * 60 * 1000;

/// The tournaments of the website being read that have had a game added, restored or corrected in
/// the seven days before `at`, the moment the reader asked, narrowed by what the reader `chose`.
/// For anybody, so it names nobody.
#[derive(Debug)]
pub struct RecentResults {
    /// The website being read, by its host.
    pub website: String,
    /// The moment the reader asked, handed down from the edge, since nothing below the web layer
    /// reads a clock.
    pub at: ReadOnlyDate,
    /// What the reader chose to narrow them by.
    pub chose: FilterChosen,
}

impl Query for RecentResults {
    type Answer = Vec<TournamentOfWebsite>;
}

/// What asking for the recent results is done by.
pub struct RecentResultsHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for RecentResultsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RecentResultsHandler")
            .finish_non_exhaustive()
    }
}

impl RecentResultsHandler {
    /// Asking `by_website` for the tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

#[async_trait]
impl QueryHandler for RecentResultsHandler {
    type Query = RecentResults;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`).
    async fn handle(&self, query: &RecentResults) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let filter = filter_for(website, &query.chose, "RecentResults.NoSuchCountry")?;
        let since =
            ReadOnlyDate::from_millis(query.at.to_millis() - SEVEN_DAYS).map_err(as_refusal)?;
        self.by_website.played_since(website, since, &filter).await
    }
}
