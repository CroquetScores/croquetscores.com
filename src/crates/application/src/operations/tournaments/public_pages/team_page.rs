//! A tournament's team, as its page in the admin shows it to whoever may change its players
//! (`team_page.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{TournamentError, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{
    TournamentAddresses, reader_as, tournament_at_address, unless_archived,
};
use crate::ports::events::event_store::EventStore;

/// The team found at `slug` in the tournament found at `address`, now or before, as its page in
/// the admin shows it to the account the reader is signed in to. It names that account and never
/// one the reader chose.
#[derive(Debug)]
pub struct TeamPage {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// Where the tournament is found, now or before: `2026/ac/spring-tests`.
    pub address: String,
    /// The website the request came to, as its host is written: a tournament is found on the
    /// website it was made on alone.
    pub website: String,
    /// The team's slug, after the tournament's address in the browser.
    pub slug: String,
}

/// A team as its page in the admin shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamAsPaged {
    /// Its id, which is what every request about it names it by.
    pub id: String,
    /// The id of the tournament it is in.
    pub tournament: String,
    /// What it is called.
    pub name: String,
    /// What it is called for short.
    pub short_name: String,
    /// The code of the flag it flies, if any.
    pub flag: Option<String>,
    /// Where its tournament is found now, as `2026/ac/spring-tests`.
    pub tournament_address: String,
    /// Where it is found in its tournament.
    pub slug: String,
    /// Its sport, by its code, where its players are asked the name the world rankings know them
    /// by, which only a sport with world rankings has, so that what is typed can be found among
    /// that sport's world ranking players. Nothing where they are not asked.
    pub world_ranking_sport: Option<String>,
    /// Whether the reader manages the tournament, and so may change its players; a world ranking
    /// officer who does not may change their world ranking names alone.
    pub manages: bool,
}

impl Query for TeamPage {
    type Answer = TeamAsPaged;
}

/// What showing a team's page is done by.
pub struct TeamPageHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TeamPageHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TeamPageHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TeamPageHandler<E> {
    /// Showing the teams of the tournaments kept in `tournaments`, found by `addresses`, to the
    /// accounts kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            addresses,
            accounts,
        }
    }
}

/// A team's players are its managers' to say, so only they see its page, with an administrator
/// and a world ranking officer of its sport, who may change their world ranking names. Who reads is
/// asked as soon as the tournament is found, so that somebody with no part in it is told nothing
/// else about it;
/// then an archived tournament, a slug it has no team at and an archived team are refused in turn,
/// since an archived tournament or team can only be restored.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TeamPageHandler<E> {
    type Query = TeamPage;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::address`, `Tournament::sport` or
    /// `Tournament::may_change_world_ranking_names` does, and each says why it does not.
    async fn handle(&self, query: &TeamPage) -> Result<TeamAsPaged, Failure> {
        let tournament = tournament_at_address(
            &self.tournaments,
            self.addresses.as_ref(),
            &query.website,
            &query.address,
        )
        .await?;
        let reader = reader_as(&self.accounts, &query.account).await?;
        if !tournament.may_change_world_ranking_names(&reader) {
            return Err(Box::new(Refused::new(
                TournamentError::NotAManager.code(),
                "Only a manager of the tournament sees its teams.",
            )));
        }
        unless_archived(&tournament)?;
        let team = tournament
            .teams()
            .into_iter()
            .find(|team| team.slug().as_str() == query.slug)
            .ok_or_else(|| {
                Box::new(Refused::new(
                    TournamentError::NoSuchTeam.code(),
                    "The tournament has no team at that address.",
                )) as Failure
            })?;
        if team.archived() {
            return Err(Box::new(Refused::new(
                "Tournament.TeamArchived",
                "An archived team can only be restored.",
            )));
        }
        let sport = tournament.sport();
        Ok(TeamAsPaged {
            id: team.id().to_string(),
            tournament: tournament.id().to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
            flag: team.flag().map(ToString::to_string),
            tournament_address: tournament.address().to_string(),
            slug: team.slug().to_string(),
            world_ranking_sport: sport.has_world_rankings().then(|| sport.code().to_owned()),
            manages: tournament.may_manage(&reader),
        })
    }
}
