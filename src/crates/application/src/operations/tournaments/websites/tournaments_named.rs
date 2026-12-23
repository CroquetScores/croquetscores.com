//! What tournaments are called (`tournaments_named.feature`).

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::{TournamentId, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::ports::events::event_store::EventStore;

/// What the tournaments `tournaments` are called, each by its id, for the list of a reader's keys
/// to say which tournament a key is limited to. A tournament there is not, or an id that is none,
/// is left out of the answer rather than refused, since a key may name a tournament that has since
/// gone and the list is still to be drawn. An archived tournament is still named, since a key
/// limited to it still is. For anybody, so it names nobody: tournaments and their names are public.
#[derive(Debug)]
pub struct TournamentsNamed {
    /// The tournaments, each by its id as it is written.
    pub tournaments: Vec<String>,
}

/// A tournament, by what it is called and the year it starts in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentNamed {
    /// Its id, as it was asked for.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The year it starts in, which tells tournaments of one name apart.
    pub year: i64,
}

impl Query for TournamentsNamed {
    type Answer = Vec<TournamentNamed>;
}

/// What asking what tournaments are called is done by. Each tournament is read from its own
/// stream: the few a reader's keys name are cheap to read, and a read model of names by id would
/// be one more thing to keep in step for nothing else to use.
pub struct TournamentsNamedHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentsNamedHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsNamedHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentsNamedHandler<E> {
    /// Reading the tournaments kept in `tournaments`.
    #[must_use]
    pub fn new(tournaments: Arc<AggregateRepository<TournamentState, E>>) -> Self {
        Self { tournaments }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentsNamedHandler<E> {
    type Query = TournamentsNamed;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::name` or `Tournament::starts` does, and each says
    /// why it does not.
    async fn handle(&self, query: &TournamentsNamed) -> Result<Vec<TournamentNamed>, Failure> {
        let mut named = Vec::new();
        // Each id once, however many keys name it, in the order they were first asked for.
        let mut seen = HashSet::new();
        for written in &query.tournaments {
            if !seen.insert(written.as_str()) {
                continue;
            }
            let Ok(id) = TournamentId::from_str(written) else {
                continue;
            };
            let Some(tournament) = self.tournaments.load(&id).await? else {
                continue;
            };
            named.push(TournamentNamed {
                id: written.clone(),
                name: tournament.name().to_string(),
                // The year of its start as it is kept, in UTC.
                year: tournament.starts().utc_year(),
            });
        }
        Ok(named)
    }
}
