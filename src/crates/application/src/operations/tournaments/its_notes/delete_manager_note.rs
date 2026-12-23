//! Deleting one of a tournament's notes, for good, by any of its managers, in its own stream.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::manager_note::ManagerNoteState;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_notes::manager_note_operations::manager_note_of;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Deleting one of a tournament's notes.
#[derive(Debug)]
pub struct DeleteManagerNote {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The note, as its id is written.
    pub note: String,
}

impl DeleteManagerNote {
    /// A deleting of a note, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        note: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            note: note.into(),
        }
    }
}

impl Command for DeleteManagerNote {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What deleting a note is done by.
pub struct DeleteManagerNoteHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    notes: Arc<AggregateRepository<ManagerNoteState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for DeleteManagerNoteHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteManagerNoteHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> DeleteManagerNoteHandler<E> {
    /// Deleting notes kept in `notes` of the tournaments kept in `tournaments`, as the accounts
    /// kept in `accounts` ask.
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

/// Deleting one of a tournament's notes. Who may is the tournament's to say, and whether the note
/// may be is the note's: one deleted already is refused as `ManagerNote.Deleted`.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for DeleteManagerNoteHandler<E> {
    type Command = DeleteManagerNote;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `ManagerNote::tournament` or `ManagerNote::delete` does, and each says
    /// why it does not.
    async fn handle(&self, command: &DeleteManagerNote) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "DeleteManagerNote.NoSuchTournament",
        )
        .await?;
        tournament
            .allow_writing_manager_notes(&by)
            .map_err(as_refusal)?;
        let mut note = manager_note_of(
            &self.notes,
            tournament.id(),
            &command.note,
            "DeleteManagerNote.NoSuchManagerNote",
        )
        .await?;
        note.delete(by.account(), command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.notes.save(&mut note).await?;
        Ok(())
    }
}
