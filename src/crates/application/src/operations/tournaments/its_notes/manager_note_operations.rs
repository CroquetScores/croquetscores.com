//! What the operations on a tournament's notes share: what a note must be, asked on the way in, and
//! the read model that finds a tournament's notes without reading what they say.

use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::manager_note_description::ManagerNoteDescription;
use croquetscores_domain::tournaments::value_objects::manager_note_title::ManagerNoteTitle;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;

/// Every rule of its own a note's `title` and `description` break, the title's before the
/// description's, as the panel asks them.
///
/// # Panics
///
/// Never in practice: only where `ManagerNoteTitle::new` does, and it says why it does not.
#[must_use]
pub fn broken_by_manager_note(title: &str, description: &str) -> Vec<BrokenRule> {
    let mut broken = Vec::new();
    if let Err(rule) = ManagerNoteTitle::new(title) {
        broken.push(BrokenRule {
            code: rule.code().as_str(),
            fields: vec!["title".into()],
        });
    }
    if let Err(rule) = ManagerNoteDescription::new(description) {
        broken.push(BrokenRule {
            code: rule.code().as_str(),
            fields: vec!["description".into()],
        });
    }
    broken
}

/// A note as a tournament's pages list it: everything but what it says.
#[derive(Debug, Clone)]
pub struct ManagerNoteHeading {
    /// Its id, as "manager-note/0d1e2f3a-…".
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Where it is found among its tournament's notes, as "lunch-is-at-noon".
    pub slug: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or when it was written if it never has been.
    pub changed_at: ReadOnlyDate,
}

/// A note as its own page reads it: its heading and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerNoteRead {
    /// Its id, as "manager-note/0d1e2f3a-…".
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Where it is found among its tournament's notes, as "lunch-is-at-noon".
    pub slug: String,
    /// What it says beneath its title, in Markdown, which is empty where it says nothing.
    pub description: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or nothing where it never has been.
    pub last_edited_at: Option<ReadOnlyDate>,
    /// When it was last edited, or when it was written if it never has been.
    pub changed_at: ReadOnlyDate,
}

/// The notes of each tournament, kept in step with every append, and listed without their
/// descriptions, which a list has no use for and which may be 750,000 characters long.
#[async_trait]
pub trait TournamentManagerNotes: Send + Sync + 'static {
    /// The notes of `tournament` not deleted, the most recently written first.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<ManagerNoteHeading>, Failure>;

    /// Every slug the notes of `tournament` have, deleted or not, since a deleted note's slug is
    /// never given to another. Asked by a command about to take one, so it holds every other
    /// asking of the tournament's until the command's work is kept or not: two asked at once are
    /// then answered one after the other, the second with the slug the first took.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn slugs_taken_in(&self, tournament: &TournamentId) -> Result<Vec<String>, Failure>;

    /// The note of `tournament` found at `slug`, with what it says, or nothing where no note of it
    /// not deleted has the slug. The one thing asked of it that reads a description, since only a
    /// note's own page shows one.
    ///
    /// # Errors
    ///
    /// The read model's own failure, and a note kept before descriptions were, whose description
    /// is not known until the read model is made again.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<ManagerNoteRead>, Failure>;
}

/// The note `written` of `tournament`, or refused as `no_such_manager_note`, the operation's own
/// code: where there is no such note, where it is another tournament's, since a note is found
/// under the tournament it is of, and where what was written is no note's id at all. A deleted
/// note is answered, for the note to refuse what it is asked.
///
/// # Errors
///
/// As above, and where notes are kept's own failure.
///
/// # Panics
///
/// Never in practice: only where `ManagerNote::tournament` does, and it says why it does not.
pub async fn manager_note_of<E: EventStore<Event = Event>>(
    notes: &AggregateRepository<ManagerNoteState, E>,
    tournament: &TournamentId,
    written: &str,
    no_such_manager_note: &'static str,
) -> Result<ManagerNote, Failure> {
    let no_such = || -> Failure {
        Box::new(Refused::new(
            no_such_manager_note,
            "The tournament has no such note.",
        ))
    };
    let id = ManagerNoteId::from_str(written).map_err(|_| no_such())?;
    notes
        .load(&id)
        .await?
        .filter(|found| found.tournament() == tournament)
        .ok_or_else(no_such)
}
