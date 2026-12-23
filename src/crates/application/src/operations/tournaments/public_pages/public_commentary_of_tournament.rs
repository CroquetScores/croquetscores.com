//! A commentary on a tournament, as its own page shows it to anybody.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::profile::account_names::AccountNames;
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, heading_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The commentary `slug` on the tournament of the website being read found at `address`, now or
/// before, as its page shows it. For anybody; `account`, the reader's where one is signed in, is
/// asked only whether they are its writer.
#[derive(Debug)]
pub struct PublicCommentaryOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The commentary's slug, as "day-one".
    pub slug: String,
    /// The account the reader is signed in to, as its id is written, or nothing where none is.
    pub account: Option<String>,
}

/// A comment as a commentary's page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicComment {
    /// Its id, which editing or deleting it names.
    pub id: String,
    /// What it says, in Markdown, as it was typed.
    pub text: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or nothing where it never was.
    pub last_edited_at: Option<ReadOnlyDate>,
}

/// The commentary a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicCommentary {
    /// Its id, which a comment added to it names.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What its writer's account is called now.
    pub writer: String,
    /// Where it is found now, as "2026/ac/spring-open/commentaries/day-one", which a comment
    /// added, edited or deleted on its page leads back to.
    pub address: String,
    /// Whether the reader asking is its writer, who alone may write in it.
    pub written_by_reader: bool,
    /// Its comments not deleted, the first written first.
    pub comments: Vec<PublicComment>,
}

/// A commentary as its page shows it, with what every page of the tournament shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentCommentaryToRead {
    /// The tournament's id, which a comment added to the commentary names too.
    pub id: String,
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, which its sections say.
    pub played_by_teams: bool,
    /// The commentary.
    pub commentary: PublicCommentary,
}

impl Query for PublicCommentaryOfTournament {
    type Answer = TournamentCommentaryToRead;
}

/// What a commentary's page is read by: the read models alone, its writer named by what the
/// account is called rather than by its events.
pub struct PublicCommentaryOfTournamentHandler {
    names: Arc<dyn AccountNames>,
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicCommentaryOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicCommentaryOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicCommentaryOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, their commentaries and
    /// comments as `commentaries` keeps them, written by accounts called as `names` says, and the
    /// notes their section bars mark kept in `notes`.
    #[must_use]
    pub fn new(
        names: Arc<dyn AccountNames>,
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        notes: Arc<dyn TournamentManagerNotes>,
        commentaries: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            names,
            addresses,
            pages,
            notes,
            commentaries,
        }
    }
}

/// An address no tournament of the website has been found at, or an archived tournament's, is
/// refused as `PublicCommentaryOfTournament.NoSuchTournament`; a slug no commentary on it has, or a
/// commentary whose writer has been forgotten, as `PublicCommentaryOfTournament.NoSuchCommentary`.
#[async_trait]
impl QueryHandler for PublicCommentaryOfTournamentHandler {
    type Query = PublicCommentaryOfTournament;

    async fn handle(
        &self,
        query: &PublicCommentaryOfTournament,
    ) -> Result<TournamentCommentaryToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicCommentaryOfTournament.NoSuchTournament",
        )
        .await?;
        let id = TournamentId::from_str(&tournament.id).map_err(as_refusal)?;
        let no_such_commentary = || -> Failure {
            Box::new(Refused::new(
                "PublicCommentaryOfTournament.NoSuchCommentary",
                "There is no such commentary.",
            ))
        };
        let commentary = self
            .commentaries
            .read(&id, &query.slug)
            .await?
            .ok_or_else(no_such_commentary)?;
        // A forgotten writer has no name to be read, and every word of the commentary is theirs,
        // so it is not one a reader is shown.
        let writer = self
            .names
            .of(std::slice::from_ref(&commentary.writer))
            .await?
            .remove(&commentary.writer)
            .ok_or_else(no_such_commentary)?;
        Ok(TournamentCommentaryToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            commentary: PublicCommentary {
                address: format!("{}/commentaries/{}", tournament.address, commentary.slug),
                written_by_reader: query.account.as_deref() == Some(commentary.writer.as_str()),
                id: commentary.id,
                title: commentary.title,
                writer,
                comments: commentary
                    .comments
                    .into_iter()
                    .map(|comment| PublicComment {
                        id: comment.id,
                        text: comment.text,
                        written_at: comment.written_at,
                        last_edited_at: comment.last_edited_at,
                    })
                    .collect(),
            },
            id: tournament.id,
        })
    }
}
