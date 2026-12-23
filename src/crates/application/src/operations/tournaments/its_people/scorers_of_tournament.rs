//! The scorers of a tournament, as a manager lists them: to see who enters its scores, and to take
//! one off.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{accounts_of, managed_by};
use crate::ports::events::event_store::EventStore;

/// The scorers of the tournament `tournament`, as the account the reader is signed in to lists
/// them. It names that account and never one the reader chose.
#[derive(Debug)]
pub struct ScorersOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

/// One of a tournament's scorers, as a manager lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedScorer {
    /// The account's id, which is what taking the scorer off names them by.
    pub id: String,
    /// The account's name, which is what a reader knows somebody by.
    pub name: String,
}

impl Query for ScorersOfTournament {
    type Answer = Vec<ListedScorer>;
}

/// What listing a tournament's scorers is done by.
pub struct ScorersOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ScorersOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ScorersOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ScorersOfTournamentHandler<E> {
    /// Listing the scorers of the tournaments kept in `tournaments`, named as the accounts kept in
    /// `accounts` are.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
        }
    }
}

/// Every account that scores the tournament, in the order they were made scorers, as its managers
/// and an administrator list them: the list is for managing its scorers. A forgotten account is not
/// answered, though the tournament still counts it among its scorers until somebody takes it off,
/// and nor is one never confirmed, which has no name to answer it by: only a confirmed account can
/// be made a scorer, so only one brought over by the import could be one.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ScorersOfTournamentHandler<E> {
    type Query = ScorersOfTournament;

    async fn handle(&self, query: &ScorersOfTournament) -> Result<Vec<ListedScorer>, Failure> {
        let tournament = managed_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "ScorersOfTournament.NoSuchTournament",
        )
        .await?;
        Ok(accounts_of(&self.accounts, tournament.scorers())
            .await?
            .into_iter()
            .filter_map(|account| {
                Some(ListedScorer {
                    id: account.id().value().to_owned(),
                    name: account.name()?.as_str().to_owned(),
                })
            })
            .collect())
    }
}
