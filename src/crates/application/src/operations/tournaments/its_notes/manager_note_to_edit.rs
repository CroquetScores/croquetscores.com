//! One of a tournament's notes, as a manager edits it: asked for by itself, from the note's own
//! stream, once a manager chooses it from a list that holds no description.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::manager_note::ManagerNoteState;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_notes::manager_note_operations::manager_note_of;
use crate::operations::tournaments::itself::tournament_operations::managed_by;
use crate::ports::events::event_store::EventStore;

/// The note `note` of the tournament `tournament`, as the account the reader is signed in to edits
/// it. It names that account and never one the reader chose.
#[derive(Debug)]
pub struct ManagerNoteToEdit {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The note, as its id is written.
    pub note: String,
}

/// One of a tournament's notes, as the panel that edits it begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerNoteAsItIs {
    /// What it is called.
    pub title: String,
    /// What it says beneath its title, in Markdown, or nothing.
    pub description: Option<String>,
}

impl Query for ManagerNoteToEdit {
    type Answer = ManagerNoteAsItIs;
}

/// What asking for a note to edit is done by.
pub struct ManagerNoteToEditHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    notes: Arc<AggregateRepository<ManagerNoteState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ManagerNoteToEditHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ManagerNoteToEditHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ManagerNoteToEditHandler<E> {
    /// Answering with notes kept in `notes` of the tournaments kept in `tournaments`, to the
    /// accounts kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        notes: Arc<AggregateRepository<ManagerNoteState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            notes,
        }
    }
}

/// The note as it is now, to a manager of its tournament. An archived tournament is answered all
/// the same, since reading a note is not changing it; a note deleted is not one there is to edit.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ManagerNoteToEditHandler<E> {
    type Query = ManagerNoteToEdit;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `ManagerNote::title` or `ManagerNote::tournament` does, and
    /// each says why it does not.
    async fn handle(&self, query: &ManagerNoteToEdit) -> Result<ManagerNoteAsItIs, Failure> {
        let tournament = managed_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "ManagerNoteToEdit.NoSuchTournament",
        )
        .await?;
        let note = manager_note_of(
            &self.notes,
            tournament.id(),
            &query.note,
            "ManagerNoteToEdit.NoSuchManagerNote",
        )
        .await?;
        if note.deleted() {
            return Err(Box::new(Refused::new(
                "ManagerNoteToEdit.NoSuchManagerNote",
                "The tournament has no such note.",
            )));
        }
        Ok(ManagerNoteAsItIs {
            title: note.title().to_string(),
            description: note.description().map(ToString::to_string),
        })
    }
}
