//! The commentaries on a tournament, as its commentaries page shows them to anybody.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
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

/// The commentaries on the tournament of the website being read found at `address`, now or
/// before, as its commentaries page shows them. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicCommentariesOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
}

/// A commentary as a tournament's commentaries page lists it and leads to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicCommentaryListed {
    /// Its id, which the page that starts one finds it by once started.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What its writer's account is called now.
    pub writer: String,
    /// Where its page is found, as "2026/ac/spring-open/commentaries/day-one".
    pub address: String,
    /// When it was started, or when a comment was last added to it or edited in it, which tells a
    /// reader whether they have read it as it is now.
    pub changed_at: ReadOnlyDate,
}

/// A tournament as its commentaries page shows it: what every page shows of it, and its
/// commentaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentCommentariesToRead {
    /// Its id, which a commentary started on it names.
    pub id: String,
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, which its sections say.
    pub played_by_teams: bool,
    /// Every commentary whose writer is not forgotten, the most recently started first.
    pub commentaries: Vec<PublicCommentaryListed>,
}

impl Query for PublicCommentariesOfTournament {
    type Answer = TournamentCommentariesToRead;
}

/// What a tournament's commentaries page is read by: the read models alone, its writers named by
/// what the accounts are called rather than by their events.
pub struct PublicCommentariesOfTournamentHandler {
    names: Arc<dyn AccountNames>,
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicCommentariesOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicCommentariesOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicCommentariesOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, their commentaries as
    /// `commentaries` keeps them, written by accounts called as `names` says, and the notes their
    /// section bars mark kept in `notes`.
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
/// refused as `PublicCommentariesOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicCommentariesOfTournamentHandler {
    type Query = PublicCommentariesOfTournament;

    async fn handle(
        &self,
        query: &PublicCommentariesOfTournament,
    ) -> Result<TournamentCommentariesToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicCommentariesOfTournament.NoSuchTournament",
        )
        .await?;
        let id = TournamentId::from_str(&tournament.id).map_err(as_refusal)?;
        // From the read model of its commentaries, which reads no comment.
        let listed = self.commentaries.listed(&id).await?;
        // A forgotten writer has no name to be read, and the read model leaves them out, which is
        // what leaves their commentaries out.
        let writers: Vec<String> = listed
            .iter()
            .map(|commentary| commentary.writer.clone())
            .collect();
        let names = self.names.of(&writers).await?;
        let commentaries = listed
            .into_iter()
            .filter_map(|commentary| {
                let writer = names.get(&commentary.writer)?.clone();
                Some(PublicCommentaryListed {
                    address: format!("{}/commentaries/{}", tournament.address, commentary.slug),
                    id: commentary.id,
                    title: commentary.title,
                    writer,
                    changed_at: commentary.changed_at,
                })
            })
            .collect();
        Ok(TournamentCommentariesToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            id: tournament.id,
            commentaries,
        })
    }
}
