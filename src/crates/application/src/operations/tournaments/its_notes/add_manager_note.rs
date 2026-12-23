//! Adding a note to a tournament, by one of its managers, in a stream of its own. It is answered
//! with the new note's id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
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
    TournamentManagerNotes, broken_by_manager_note,
};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Adding a note to a tournament.
#[derive(Debug)]
pub struct AddManagerNote {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the note is called, as it was typed.
    pub title: String,
    /// What it says beneath its title, as it was typed; empty for nothing.
    pub description: String,
}

impl AddManagerNote {
    /// An adding of a note, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            title: title.into(),
            description: description.into(),
        }
    }
}

impl Command for AddManagerNote {
    type Answer = ManagerNoteId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a note to be added must be, asked on the way in.
#[derive(Debug, Default)]
pub struct AddManagerNoteValidator;

impl CommandValidator for AddManagerNoteValidator {
    type Command = AddManagerNote;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_manager_note` does, and it says why it does not.
    fn validate(&self, command: &AddManagerNote) -> Vec<BrokenRule> {
        broken_by_manager_note(&command.title, &command.description)
    }
}

/// What adding a note is done by.
pub struct AddManagerNoteHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    notes: Arc<AggregateRepository<ManagerNoteState, E>>,
    headings: Arc<dyn TournamentManagerNotes>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddManagerNoteHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddManagerNoteHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddManagerNoteHandler<E> {
    /// Adding notes kept in `notes` to the tournaments kept in `tournaments`, as the accounts
    /// kept in `accounts` ask, told which slugs the tournament's notes have taken by `headings`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        notes: Arc<AggregateRepository<ManagerNoteState, E>>,
        headings: Arc<dyn TournamentManagerNotes>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            notes,
            headings,
        }
    }
}

/// Adding a note to a tournament. Who may is the tournament's to say, since it knows its
/// managers, and it records nothing of its own.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddManagerNoteHandler<E> {
    type Command = AddManagerNote;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `ManagerNote::add` or `ManagerNoteTitle::new` does, and each says why
    /// it does not.
    async fn handle(&self, command: &AddManagerNote) -> Result<ManagerNoteId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddManagerNote.NoSuchTournament",
        )
        .await?;
        tournament
            .allow_writing_manager_notes(&by)
            .map_err(as_refusal)?;
        let id = ManagerNoteId::mint();
        let title = ManagerNoteTitle::new(&command.title).map_err(as_refusal)?;
        let description = ManagerNoteDescription::new(&command.description).map_err(as_refusal)?;
        // Found at a slug none of the tournament's other notes has, deleted or not, which the
        // read model of its notes knows.
        let taken = self.headings.slugs_taken_in(tournament.id()).await?;
        let mut note = ManagerNote::add(
            id.clone(),
            tournament.id(),
            &title,
            description.as_ref(),
            &taken,
            by.account(),
            command.stamp().requested_at(),
        );
        self.notes.save(&mut note).await?;
        Ok(id)
    }
}
