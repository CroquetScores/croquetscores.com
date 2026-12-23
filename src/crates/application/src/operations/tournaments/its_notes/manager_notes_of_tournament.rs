//! The notes of a tournament, as a manager lists them to find one, edit it and delete it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_notes::manager_note_operations::{
    ManagerNoteHeading, TournamentManagerNotes,
};
use crate::operations::tournaments::itself::tournament_operations::managed_by;
use crate::ports::events::event_store::EventStore;

/// The notes of the tournament `tournament`, as the account the reader is signed in to lists them.
/// It names that account and never one the reader chose.
#[derive(Debug)]
pub struct ManagerNotesOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

impl Query for ManagerNotesOfTournament {
    type Answer = Vec<ManagerNoteHeading>;
}

/// What listing a tournament's notes is done by.
pub struct ManagerNotesOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    headings: Arc<dyn TournamentManagerNotes>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ManagerNotesOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ManagerNotesOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ManagerNotesOfTournamentHandler<E> {
    /// Listing the notes `headings` keeps of the tournaments kept in `tournaments`, to the
    /// accounts kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        headings: Arc<dyn TournamentManagerNotes>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            headings,
        }
    }
}

/// Every note the tournament has, to a manager of it, the most recently written first and none
/// deleted. It is answered from the read model, which holds no description, since a list is not
/// where a note is read. An archived tournament is answered all the same, since listing is not
/// changing.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ManagerNotesOfTournamentHandler<E> {
    type Query = ManagerNotesOfTournament;

    async fn handle(
        &self,
        query: &ManagerNotesOfTournament,
    ) -> Result<Vec<ManagerNoteHeading>, Failure> {
        let tournament = managed_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "ManagerNotesOfTournament.NoSuchTournament",
        )
        .await?;
        self.headings.of(tournament.id()).await
    }
}
