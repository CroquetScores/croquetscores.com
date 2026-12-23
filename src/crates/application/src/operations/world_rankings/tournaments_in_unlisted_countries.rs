//! The tournaments played in a country the world rankings' list of their sport does not name, for
//! an administrator to check (`tournaments_in_unlisted_countries.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::text::by_name;
use croquetscores_domain::tournaments::value_objects::countries::Countries;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite;
use crate::ports::events::event_store::EventStore;
use crate::ports::world_rankings::world_ranking_countries::WorldRankingCountries;
use crate::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// The tournaments played in a country the list of their sport does not name, in order of the
/// country's name, those of one country by the day they started and then by name, as the account
/// the reader is signed in to lists them. Only an administrator can ask: anybody else is refused
/// with `Account.NotAnAdministrator`.
#[derive(Debug)]
pub struct TournamentsInUnlistedCountries {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
}

/// A tournament played in a country the list of its sport does not name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentInUnlistedCountry {
    /// What it is called.
    pub name: String,
    /// The code of the country it is played in.
    pub country: String,
    /// The country's name, in English.
    pub country_name: String,
    /// Where it is found, as `2026/ac/spring-open`.
    pub address: String,
}

impl Query for TournamentsInUnlistedCountries {
    type Answer = Vec<TournamentInUnlistedCountry>;
}

/// What listing them is done by.
pub struct TournamentsInUnlistedCountriesHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    tournaments: Arc<dyn TournamentsByWebsite>,
    lists: Arc<dyn WorldRankingCountries>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentsInUnlistedCountriesHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsInUnlistedCountriesHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentsInUnlistedCountriesHandler<E> {
    /// Listing the tournaments `tournaments` holds that are in a country `lists` does not name,
    /// for the administrators among `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        tournaments: Arc<dyn TournamentsByWebsite>,
        lists: Arc<dyn WorldRankingCountries>,
    ) -> Self {
        Self {
            accounts,
            tournaments,
            lists,
        }
    }
}

/// Every tournament the read model holds, kept when the list of its own sport does not name the
/// country it is played in. A sport with no list is left out, since there is nothing to judge it
/// by.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentsInUnlistedCountriesHandler<E> {
    type Query = TournamentsInUnlistedCountries;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `WorldRankingCountries::countries_of` does, as it says an implementation may. Where
    /// the domain's tables of countries are not ones that make countries, which is a fault in them
    /// (`Countries::there_are`). Otherwise never in practice: only where `by_name` does, and it
    /// says why it does not.
    async fn handle(
        &self,
        query: &TournamentsInUnlistedCountries,
    ) -> Result<Vec<TournamentInUnlistedCountry>, Failure> {
        administrator_asking(&self.accounts, &query.account).await?;
        // The read model answers the soonest first and those starting on the same day by name, so
        // that sorting by country alone, which keeps the order of equals, leaves each country's
        // tournaments in the order wanted.
        let mut unlisted: Vec<TournamentInUnlistedCountry> = self
            .tournaments
            .with_sports()
            .await?
            .into_iter()
            .filter(|tournament| {
                tournament
                    .sport
                    .parse::<WorldRankingSport>()
                    .is_ok_and(|sport| {
                        !self.lists.countries_of(sport).contains(&tournament.country)
                    })
            })
            .map(|tournament| TournamentInUnlistedCountry {
                country_name: Countries::there_are()
                    .find(&tournament.country)
                    .map_or_else(
                        || tournament.country.clone(),
                        |found| found.name().to_owned(),
                    ),
                name: tournament.name,
                country: tournament.country,
                address: tournament.address,
            })
            .collect();
        unlisted.sort_by(|one, other| by_name(&one.country_name, &other.country_name));
        Ok(unlisted)
    }
}
