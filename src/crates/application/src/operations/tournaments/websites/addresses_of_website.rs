//! Where each tournament of a website is found, for the sitemap to list
//! (`addresses_of_website.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite;

/// Where each tournament of the website being read is found, as `2026/ac/spring-open`: the
/// address it has now, once each, none archived, since a reader is not sent to one. For anybody,
/// so it names nobody.
#[derive(Debug)]
pub struct AddressesOfWebsite {
    /// The website being read, by its host.
    pub website: String,
}

impl Query for AddressesOfWebsite {
    type Answer = Vec<String>;
}

/// What asking for the addresses of a website's tournaments is done by, as the read model keeps
/// them.
pub struct AddressesOfWebsiteHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for AddressesOfWebsiteHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddressesOfWebsiteHandler")
            .finish_non_exhaustive()
    }
}

impl AddressesOfWebsiteHandler {
    /// Asking `by_website` for the addresses.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

#[async_trait]
impl QueryHandler for AddressesOfWebsiteHandler {
    type Query = AddressesOfWebsite;

    async fn handle(&self, query: &AddressesOfWebsite) -> Result<Vec<String>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        self.by_website.addresses_of(website).await
    }
}
