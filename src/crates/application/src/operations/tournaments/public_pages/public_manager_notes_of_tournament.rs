//! The manager's notes of a tournament, as its Notes page lists them to anybody.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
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

/// The notes of the tournament of the website being read found at `address`, now or before, as
/// its Notes page lists them. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicManagerNotesOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
}

/// A note as a tournament's Notes page lists it and leads to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicManagerNoteListed {
    /// Its id, which tells a reader's browser whether they have read it as it is now.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Where its page is found, as "2026/ac/spring-open/notes/lunch-is-at-noon".
    pub address: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or when it was written if it never has been.
    pub changed_at: ReadOnlyDate,
}

/// A tournament as its Notes page shows it: what every page shows of it, and its notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentManagerNotesToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, which its sections say.
    pub played_by_teams: bool,
    /// Every note not deleted, the most recently written first.
    pub manager_notes: Vec<PublicManagerNoteListed>,
}

impl Query for PublicManagerNotesOfTournament {
    type Answer = TournamentManagerNotesToRead;
}

/// What a tournament's Notes page is read by: the read models alone, the notes from the read model
/// of them, which holds their titles and not what they say, since a list is not where a note is
/// read.
pub struct PublicManagerNotesOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicManagerNotesOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicManagerNotesOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicManagerNotesOfTournamentHandler {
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
/// refused as `PublicManagerNotesOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicManagerNotesOfTournamentHandler {
    type Query = PublicManagerNotesOfTournament;

    async fn handle(
        &self,
        query: &PublicManagerNotesOfTournament,
    ) -> Result<TournamentManagerNotesToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicManagerNotesOfTournament.NoSuchTournament",
        )
        .await?;
        let id = TournamentId::from_str(&tournament.id).map_err(as_refusal)?;
        let manager_notes = self
            .notes
            .of(&id)
            .await?
            .into_iter()
            .map(|note| PublicManagerNoteListed {
                // A note keeps its slug when its title is edited, so its page is still found.
                address: format!("{}/notes/{}", tournament.address, note.slug),
                id: note.id,
                title: note.title,
                written_at: note.written_at,
                changed_at: note.changed_at,
            })
            .collect();
        Ok(TournamentManagerNotesToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            manager_notes,
        })
    }
}
