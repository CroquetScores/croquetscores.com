//! How the teams of a tournament played by teams stand, as its Summary section shows it to
//! anybody.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::CompetitionGames;
use crate::operations::tournaments::its_competitions::team_standings::{
    TeamStanding, standings_of, teams_to_stand,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, heading_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// How the teams of the tournament of the website being read found at `address`, now or before,
/// stand. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicTeamSummaryOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-tests".
    pub address: String,
}

/// How the teams of a tournament played by teams stand, and the tournament.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSummaryToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Each team in use, in the tournament's order.
    pub teams: Vec<TeamStanding>,
    /// Whether any of its tests in use has matches the best of more than 1; where none has, a
    /// match is its one game.
    pub best_of_more_than_one: bool,
    /// The ids of the teams ranked, as `Standings::ranked` says.
    pub ranked: Vec<String>,
    /// Whether the summary shows net matches and net games, which a tournament in the Interstate
    /// Shield format does and no other.
    pub shows_nets: bool,
}

impl Query for PublicTeamSummaryOfTournament {
    type Answer = TeamSummaryToRead;
}

/// What a tournament's team summary is read by: the read models alone. It is counted when it is
/// asked for from the games the tests keep, since a summary is counted from every test in use at
/// once.
pub struct PublicTeamSummaryOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicTeamSummaryOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicTeamSummaryOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicTeamSummaryOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, with their tests'
    /// games kept in `games`, and the notes and the commentaries their section bars mark kept in
    /// `notes` and `commentaries`.
    #[must_use]
    pub fn new(
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        games: Arc<dyn CompetitionGames>,
        notes: Arc<dyn TournamentManagerNotes>,
        commentaries: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            addresses,
            pages,
            games,
            notes,
            commentaries,
        }
    }
}

/// A Standard tournament is refused as `PublicTeamSummaryOfTournament.NotPlayedByTeams`, and an
/// address no tournament of the website has been found at, or an archived tournament's, as
/// `PublicTeamSummaryOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicTeamSummaryOfTournamentHandler {
    type Query = PublicTeamSummaryOfTournament;

    async fn handle(
        &self,
        query: &PublicTeamSummaryOfTournament,
    ) -> Result<TeamSummaryToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicTeamSummaryOfTournament.NoSuchTournament",
        )
        .await?;
        if !format_of_page(&tournament)?.is_team_format() {
            return Err(Box::new(Refused::new(
                "PublicTeamSummaryOfTournament.NotPlayedByTeams",
                "The tournament is not played by teams.",
            )));
        }
        let kept = teams_to_stand(self.pages.as_ref(), self.games.as_ref(), &tournament).await?;
        let standings = standings_of(&tournament, &kept, |_| true)?;
        Ok(TeamSummaryToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            teams: standings.teams,
            best_of_more_than_one: standings.best_of_more_than_one,
            ranked: standings.ranked,
            shows_nets: standings.shows_nets,
        })
    }
}
