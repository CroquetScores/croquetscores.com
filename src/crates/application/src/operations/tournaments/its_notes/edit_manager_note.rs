//! Editing one of a tournament's notes, by any of its managers, in its own stream.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::manager_note::ManagerNoteState;
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::value_objects::manager_note_description::ManagerNoteDescription;
use croquetscores_domain::tournaments::value_objects::manager_note_title::ManagerNoteTitle;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_notes::manager_note_operations::{
    broken_by_manager_note, manager_note_of,
};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Editing one of a tournament's notes.
#[derive(Debug)]
pub struct EditManagerNote {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The note, as its id is written.
    pub note: String,
    /// What the note is to be called, as it was typed.
    pub title: String,
    /// What it is to say beneath its title, as it was typed; empty for nothing.
    pub description: String,
}

impl EditManagerNote {
    /// An editing of a note, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        note: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            note: note.into(),
            title: title.into(),
            description: description.into(),
        }
    }
}

impl Command for EditManagerNote {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a note to be edited must be, asked on the way in.
#[derive(Debug, Default)]
pub struct EditManagerNoteValidator;

impl CommandValidator for EditManagerNoteValidator {
    type Command = EditManagerNote;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_manager_note` does, and it says why it does not.
    fn validate(&self, command: &EditManagerNote) -> Vec<BrokenRule> {
        broken_by_manager_note(&command.title, &command.description)
    }
}

/// What editing a note is done by.
pub struct EditManagerNoteHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    notes: Arc<AggregateRepository<ManagerNoteState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for EditManagerNoteHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditManagerNoteHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> EditManagerNoteHandler<E> {
    /// Editing notes kept in `notes` of the tournaments kept in `tournaments`, as the accounts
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

/// Editing one of a tournament's notes. Who may is the tournament's to say, and whether the note
/// may be is the note's: one deleted is refused as `ManagerNote.Deleted`.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for EditManagerNoteHandler<E> {
    type Command = EditManagerNote;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `ManagerNote::tournament`, `ManagerNote::edit` or
    /// `ManagerNoteTitle::new` does, and each says why it does not.
    async fn handle(&self, command: &EditManagerNote) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "EditManagerNote.NoSuchTournament",
        )
        .await?;
        tournament
            .allow_writing_manager_notes(&by)
            .map_err(as_refusal)?;
        let mut note = manager_note_of(
            &self.notes,
            tournament.id(),
            &command.note,
            "EditManagerNote.NoSuchManagerNote",
        )
        .await?;
        let title = ManagerNoteTitle::new(&command.title).map_err(as_refusal)?;
        let description = ManagerNoteDescription::new(&command.description).map_err(as_refusal)?;
        note.edit(
            &title,
            description.as_ref(),
            by.account(),
            command.stamp().requested_at(),
        )
        .map_err(as_refusal)?;
        self.notes.save(&mut note).await?;
        Ok(())
    }
}
