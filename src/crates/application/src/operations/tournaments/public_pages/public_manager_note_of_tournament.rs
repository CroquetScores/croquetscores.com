//! One of a tournament's manager's notes, as its own page shows it to anybody.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, heading_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The note found at `slug` of the tournament of the website being read found at `address`, now
/// or before, as its page shows it. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicManagerNoteOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The note's slug, as "lunch-is-at-noon".
    pub slug: String,
}

/// The note a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicManagerNote {
    /// Its id, which tells a reader's browser that they have now read it as it is.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What it says beneath its title, in Markdown, or nothing where it says nothing.
    pub description: Option<String>,
    /// Where it is found now, as "2026/ac/spring-open/notes/lunch-is-at-noon".
    pub address: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or nothing where it never has been.
    pub last_edited_at: Option<ReadOnlyDate>,
    /// When it was last edited, or when it was written if it never has been, which tells a
    /// reader's browser that they have now read it as it is.
    pub changed_at: ReadOnlyDate,
}

/// A note as its page shows it, with what every page of the tournament shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentManagerNoteToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, which its sections say.
    pub played_by_teams: bool,
    /// The note.
    pub manager_note: PublicManagerNote,
}

impl Query for PublicManagerNoteOfTournament {
    type Answer = TournamentManagerNoteToRead;
}

/// What a note's page is read by: the read models alone, the note found at its slug and read with
/// what it says from the read model of the tournament's notes, which keeps it as its events say.
pub struct PublicManagerNoteOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicManagerNoteOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicManagerNoteOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicManagerNoteOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, their notes as `notes`
    /// keeps them, and the commentaries their section bars mark kept in `commentaries`.
    #[must_use]
    pub fn new(
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        notes: Arc<dyn TournamentManagerNotes>,
        commentaries: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            addresses,
            pages,
            notes,
            commentaries,
        }
    }
}

/// An address no tournament of the website has been found at, or an archived tournament's, is
/// refused as `PublicManagerNoteOfTournament.NoSuchTournament`; a slug no note of it not deleted
/// has as `PublicManagerNoteOfTournament.NoSuchManagerNote`.
#[async_trait]
impl QueryHandler for PublicManagerNoteOfTournamentHandler {
    type Query = PublicManagerNoteOfTournament;

    async fn handle(
        &self,
        query: &PublicManagerNoteOfTournament,
    ) -> Result<TournamentManagerNoteToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicManagerNoteOfTournament.NoSuchTournament",
        )
        .await?;
        let id = TournamentId::from_str(&tournament.id).map_err(as_refusal)?;
        let Some(note) = self.notes.read(&id, &query.slug).await? else {
            return Err(Box::new(Refused::new(
                "PublicManagerNoteOfTournament.NoSuchManagerNote",
                "The tournament has no such note.",
            )));
        };
        Ok(TournamentManagerNoteToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            manager_note: PublicManagerNote {
                address: format!("{}/notes/{}", tournament.address, note.slug),
                id: note.id,
                title: note.title,
                // Nothing where it says nothing. The site keeps descriptions trimmed, so one of
                // spaces alone is not looked for.
                description: Some(note.description).filter(|said| !said.is_empty()),
                written_at: note.written_at,
                last_edited_at: note.last_edited_at,
                changed_at: note.changed_at,
            },
        })
    }
}
