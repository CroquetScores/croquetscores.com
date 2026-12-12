//! A note a tournament's managers wrote for its readers: a title, and a description in
//! Markdown if the title does not say it all.
//!
//! It is kept under its own id, as an aggregate of its own rather than a part of its
//! tournament, as a commentary is, since a tournament is read on every one of its pages
//! and a note's description may be 750,000 characters long: it is read only by whatever
//! reads the note. What every page says of the notes is kept for it by a read model.
//!
//! Who may add, edit or delete one is its tournament's to say, and whatever asks has
//! asked the tournament first.

mod id;

pub use id::{ManagerNoteId, ManagerNoteKind};

use std::fmt;
use std::str::FromStr;

use crate::accounts::account::AccountId;
use crate::aggregate_root::{AggregateRoot, State};
use crate::events::{Event, ManagerNoteAdded, ManagerNoteDeleted, ManagerNoteEdited};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::tournament::TournamentId;
use crate::tournaments::value_objects::manager_note_description::ManagerNoteDescription;
use crate::tournaments::value_objects::manager_note_title::ManagerNoteTitle;

/// Every reason a note refuses what it is asked, or is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerNoteError {
    /// The note is deleted, and is gone for good.
    Deleted,
    /// A stream that did not begin by adding the note is not a note's. The old site finds
    /// this out when something asks the note which tournament it is of, and throws.
    NotAdded,
    /// A kept event says something a note cannot be made from: an id, a title, a slug or a
    /// moment that is not one. Not a code of the old site's, which throws a type error.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl ManagerNoteError {
    /// The code of the refusal, which is the old site's where it has one.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Deleted => "ManagerNote.Deleted",
            Self::NotAdded => "ManagerNote.NotAdded",
            Self::Unreadable { .. } => "ManagerNote.Unreadable",
        }
    }
}

impl fmt::Display for ManagerNoteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ManagerNoteError {}

/// What a note is, as what has happened to it leaves it.
#[derive(Debug, Default)]
pub struct ManagerNoteState {
    tournament: Option<TournamentId>,
    title: Option<ManagerNoteTitle>,
    slug: Option<Slug>,
    description: Option<ManagerNoteDescription>,
    written_at: Option<ReadOnlyDate>,
    last_edited_at: Option<ReadOnlyDate>,
    deleted: bool,
}

fn unreadable(what: &str, why: impl fmt::Display) -> ManagerNoteError {
    ManagerNoteError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

impl State for ManagerNoteState {
    type Event = Event;
    type Kind = ManagerNoteKind;
    type Error = ManagerNoteError;

    /// How `event` changes this, as [`State::apply`] says.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    fn apply(&mut self, event: &Event) -> Result<(), ManagerNoteError> {
        // Read all of what an event says before any of it changes the note, so that an
        // event that cannot be applied leaves it as it was.
        match event {
            Event::ManagerNoteAdded(added) => {
                let tournament = TournamentId::from_str(&added.tournament_id)
                    .map_err(|why| unreadable("the tournament", why.code()))?;
                let title = ManagerNoteTitle::new(&added.title)
                    .map_err(|why| unreadable("the title", why))?;
                let slug = Slug::from_str(&added.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let description = ManagerNoteDescription::new(&added.description)
                    .map_err(|why| unreadable("the description", why))?;
                let written_at = ReadOnlyDate::from_str(&added.occurred_at)
                    .map_err(|why| unreadable("the moment", why.code()))?;
                self.tournament = Some(tournament);
                self.title = Some(title);
                self.slug = Some(slug);
                self.description = description;
                self.written_at = Some(written_at);
            }
            Event::ManagerNoteEdited(edited) => {
                let title = ManagerNoteTitle::new(&edited.title)
                    .map_err(|why| unreadable("the title", why))?;
                let description = ManagerNoteDescription::new(&edited.description)
                    .map_err(|why| unreadable("the description", why))?;
                let last_edited_at = ReadOnlyDate::from_str(&edited.occurred_at)
                    .map_err(|why| unreadable("the moment", why.code()))?;
                self.title = Some(title);
                self.description = description;
                self.last_edited_at = Some(last_edited_at);
            }
            Event::ManagerNoteDeleted(deleted) => {
                // Not used, but read, because the old site refuses every kept event whose
                // moment cannot be read (EventRegistry), a deletion's among them.
                ReadOnlyDate::from_str(&deleted.occurred_at)
                    .map_err(|why| unreadable("the moment", why.code()))?;
                self.deleted = true;
            }
            // The events of a note's stream are these three, and the old site passes over
            // any other without a word.
            _ => {}
        }
        Ok(())
    }
}

/// A note a tournament's managers wrote.
pub type ManagerNote = AggregateRoot<ManagerNoteState>;

impl ManagerNote {
    /// A new note `id` of `tournament`, written by `by` at `at`, found at the first slug of
    /// its title that none of `taken`, the slugs the tournament's other notes have, deleted
    /// or not, is.
    ///
    /// The title and the description are made before this, and are refused as any is.
    ///
    /// # Panics
    ///
    /// Never in practice: a title is one a slug can be made of, `slugs_for` always has a last, and
    /// what is recorded is what a note can apply.
    #[must_use]
    pub fn add(
        id: ManagerNoteId,
        tournament: &TournamentId,
        title: &ManagerNoteTitle,
        description: Option<&ManagerNoteDescription>,
        taken: &[String],
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Self {
        let slug = Slug::from_name(title.as_str()).expect("a title is one a slug can be made of");
        let slug = first_free(&slug, &id, taken);
        let mut note = Self::new(id, ManagerNoteState::default());
        note.record(Event::ManagerNoteAdded(ManagerNoteAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            tournament_id: tournament.to_string(),
            title: title.to_string(),
            description: description.map_or_else(String::new, ToString::to_string),
            slug: slug.to_string(),
        }));
        note
    }

    /// The note `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `ManagerNote.Unreadable` where an event says something a note cannot be made from,
    /// and `ManagerNote.NotAdded` where the stream did not begin by adding the note. A
    /// stream like either is refused whole, and not made into half of a note.
    ///
    /// # Panics
    ///
    /// Never in practice: see `apply`, on [`ManagerNoteState`].
    pub fn from_stream(id: ManagerNoteId, events: &[Event]) -> Result<Self, ManagerNoteError> {
        let note = Self::rebuilt_from(id, ManagerNoteState::default(), events)?;
        if note.state().tournament.is_none() {
            return Err(ManagerNoteError::NotAdded);
        }
        Ok(note)
    }

    // Every note's stream begins by adding it, which `add` and `from_stream` see to, so
    // what the note was added with is always there.
    const ADDED: &'static str = "a note's stream begins by adding it";

    /// The tournament it is a note of.
    ///
    /// # Panics
    ///
    /// Never: a note is made by adding it, or rebuilt from a stream that did.
    #[must_use]
    pub fn tournament(&self) -> &TournamentId {
        self.state().tournament.as_ref().expect(Self::ADDED)
    }

    /// What it is called.
    ///
    /// # Panics
    ///
    /// Never: see `tournament`.
    #[must_use]
    pub fn title(&self) -> &ManagerNoteTitle {
        self.state().title.as_ref().expect(Self::ADDED)
    }

    /// Where it is found among its tournament's notes, made from its title when it was
    /// added and kept when the title is edited, so that a link to it still finds it.
    ///
    /// # Panics
    ///
    /// Never: see `tournament`.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        self.state().slug.as_ref().expect(Self::ADDED)
    }

    /// What it says beneath its title, or nothing where it says nothing more.
    #[must_use]
    pub fn description(&self) -> Option<&ManagerNoteDescription> {
        self.state().description.as_ref()
    }

    /// When it was written.
    ///
    /// # Panics
    ///
    /// Never: see `tournament`.
    #[must_use]
    pub fn written_at(&self) -> ReadOnlyDate {
        self.state().written_at.expect(Self::ADDED)
    }

    /// When it was last edited, or nothing when it never has been.
    #[must_use]
    pub fn last_edited_at(&self) -> Option<ReadOnlyDate> {
        self.state().last_edited_at
    }

    /// Whether it has been deleted, and is gone for good.
    #[must_use]
    pub fn deleted(&self) -> bool {
        self.state().deleted
    }

    /// That the note is now called `title` and says `description`, keeping when it was
    /// written. An edit that changes nothing records nothing, so that a note is not made
    /// news to its readers again for nothing.
    ///
    /// # Errors
    ///
    /// `ManagerNote.Deleted` once it is deleted.
    ///
    /// # Panics
    ///
    /// Never in practice: a note is made by adding it or rebuilt from a stream that did, and what
    /// is recorded is what a note can apply.
    pub fn edit(
        &mut self,
        title: &ManagerNoteTitle,
        description: Option<&ManagerNoteDescription>,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), ManagerNoteError> {
        self.refuse_once_deleted()?;
        if self.title() == title && self.description() == description {
            return Ok(());
        }
        self.record(Event::ManagerNoteEdited(ManagerNoteEdited {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            title: title.to_string(),
            description: description.map_or_else(String::new, ToString::to_string),
        }));
        Ok(())
    }

    /// That the note is gone, for good.
    ///
    /// # Errors
    ///
    /// `ManagerNote.Deleted` once it is deleted already.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a note can apply.
    pub fn delete(&mut self, by: &AccountId, at: ReadOnlyDate) -> Result<(), ManagerNoteError> {
        self.refuse_once_deleted()?;
        self.record(Event::ManagerNoteDeleted(ManagerNoteDeleted {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    fn refuse_once_deleted(&self) -> Result<(), ManagerNoteError> {
        if self.deleted() {
            Err(ManagerNoteError::Deleted)
        } else {
            Ok(())
        }
    }
}
