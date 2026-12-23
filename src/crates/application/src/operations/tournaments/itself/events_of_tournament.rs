//! Every event kept of a tournament, as an administrator reads them (`events_of_tournament.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::{TournamentId, TournamentState};
use serde_json::Value;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::itself::tournament_operations::{
    TournamentAddresses, tournament_of_website_at,
};
use crate::ports::events::event_store::EventStore;

/// The events of the tournament found at `address`, as the account the reader is signed in to
/// reads them. Only an administrator can ask: anybody else is refused with
/// `Account.NotAnAdministrator`, a tournament's manager among them, since what an event carried is
/// answered as it was kept.
#[derive(Debug)]
pub struct EventsOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// Where the tournament is found, now or before: `2026/ac/spring-open`.
    pub address: String,
    /// The website the request came to, as its host is written: a tournament is found on the
    /// website it was made on alone.
    pub website: String,
}

/// One event as it was kept, for an administrator to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptTournamentEvent {
    /// The kind of event it is, as it is kept: `tournament-created`.
    pub kind: String,
    /// The stream it was kept in: `tournament/0d1e2f3a-…`.
    pub stream: String,
    /// When it happened, as the event says: `2026-10-09T10:00:00.000Z`, or empty where it says
    /// nothing of it.
    pub happened_at: String,
    /// Everything the event carried, as it was kept.
    pub carried: Value,
}

/// The tournament, as the page that lists its events is headed, and its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventsOfTournamentAnswered {
    /// What the tournament is called now.
    pub name: String,
    /// Its events, oldest first.
    pub events: Vec<KeptTournamentEvent>,
}

impl Query for EventsOfTournament {
    type Answer = EventsOfTournamentAnswered;
}

/// Every event kept of a tournament, as it was kept. A tournament is not kept in one stream: its
/// own holds what happened to it, and each of its competitions, commentaries and manager notes has
/// one of its own.
#[async_trait]
pub trait TournamentEvents: Send + Sync + 'static {
    /// The events of `tournament`, oldest first, in the order they were kept.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<KeptTournamentEvent>, Failure>;
}

/// What reading a tournament's events is done by.
pub struct EventsOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    events: Arc<dyn TournamentEvents>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for EventsOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EventsOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> EventsOfTournamentHandler<E> {
    /// Reading the events `events` keeps of the tournaments kept in `tournaments`, found by
    /// `addresses`, for the administrators among `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        events: Arc<dyn TournamentEvents>,
    ) -> Self {
        Self {
            tournaments,
            addresses,
            accounts,
            events,
        }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for EventsOfTournamentHandler<E> {
    type Query = EventsOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::name` does, and it says why it does not.
    async fn handle(
        &self,
        query: &EventsOfTournament,
    ) -> Result<EventsOfTournamentAnswered, Failure> {
        // Who asks is looked at first, so that a reader who may not is told no more than that,
        // whether or not the tournament is there.
        administrator_asking(&self.accounts, &query.account).await?;
        // Every address a tournament has held and not only the ones a reader is sent to: an
        // archived tournament has events too, and one that was moved still leads to it.
        let tournament = tournament_of_website_at(
            &self.tournaments,
            &*self.addresses,
            &query.website,
            &query.address,
            "EventsOfTournament.NoSuchTournament",
        )
        .await?;
        Ok(EventsOfTournamentAnswered {
            name: tournament.name().to_string(),
            events: self.events.of(tournament.id()).await?,
        })
    }
}
