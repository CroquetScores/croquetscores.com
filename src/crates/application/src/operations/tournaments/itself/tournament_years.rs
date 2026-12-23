//! The years a website has tournaments in, for the home page's secondary navigation and the pages
//! of a sport's tournaments in a year (`tournament_years.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite;

/// The years the website being read has a tournament starting in, of the sport whose code is
/// `sport` where one is given, the newest first, each once. For anybody, so it names nobody.
#[derive(Debug)]
pub struct TournamentYears {
    /// The website being read, by its host.
    pub website: String,
    /// The code of the sport the years are of, or nothing for every sport's.
    pub sport: Option<String>,
}

impl Query for TournamentYears {
    type Answer = Vec<i32>;
}

/// What asking for the years is done by.
pub struct TournamentYearsHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentYearsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentYearsHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentYearsHandler {
    /// Asking `by_website` for the years.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

/// A sport there is not is refused as the sport refuses it, and one the website does not offer as
/// one no tournament of the website could be of.
#[async_trait]
impl QueryHandler for TournamentYearsHandler {
    type Query = TournamentYears;

    async fn handle(&self, query: &TournamentYears) -> Result<Vec<i32>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let Some(written) = &query.sport else {
            return self.by_website.years_of(website, None).await;
        };
        let sport = Sport::from_str(written).map_err(as_refusal)?;
        if !sports_offered(website.site()).contains(&sport) {
            return Err(Box::new(Refused::new(
                "TournamentYears.SportNotOffered",
                "The website does not offer the sport.",
            )));
        }
        self.by_website.years_of(website, Some(sport)).await
    }
}
