//! The tournaments at some addresses (`tournaments_at_addresses.feature`).

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::{
    TournamentOfWebsite, TournamentsByWebsite,
};

/// The tournaments of the website being read that are found at `addresses`, each written as
/// `2026/ac/spring-open`, in the order the addresses were given. An address no tournament is found
/// at is left out of the answer rather than refused, since a device may remember a tournament that
/// has since gone. For anybody, so it names nobody.
#[derive(Debug)]
pub struct TournamentsAtAddresses {
    /// The website being read, by its host.
    pub website: String,
    /// The addresses, in the order the reader visited them.
    pub addresses: Vec<String>,
}

impl Query for TournamentsAtAddresses {
    type Answer = Vec<TournamentOfWebsite>;
}

/// What asking for the tournaments at some addresses is done by, as the read model keeps them.
pub struct TournamentsAtAddressesHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentsAtAddressesHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsAtAddressesHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsAtAddressesHandler {
    /// Asking `by_website` for the tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

#[async_trait]
impl QueryHandler for TournamentsAtAddressesHandler {
    type Query = TournamentsAtAddresses;

    async fn handle(
        &self,
        query: &TournamentsAtAddresses,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        // Each once, in the order first given, so that an address asked about twice does not put
        // its tournament in the list twice.
        let mut seen = HashSet::new();
        let addresses: Vec<String> = query
            .addresses
            .iter()
            .filter(|address| seen.insert(address.as_str()))
            .cloned()
            .collect();
        self.by_website.at_addresses(website, &addresses).await
    }
}
