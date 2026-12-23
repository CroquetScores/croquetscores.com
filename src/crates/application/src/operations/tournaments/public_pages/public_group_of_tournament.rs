//! How the teams of a group of a tournament's tests stand, as the group's page shows it to
//! anybody.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::CompetitionGames;
use crate::operations::tournaments::its_competitions::team_standings::{
    standings_of, teams_to_stand,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::public_team_summary_of_tournament::TeamSummaryToRead;
use crate::operations::tournaments::public_pages::tournament_for_readers::{
    CompetitionOfTournament, GroupOfTest, TournamentCommentaries,
};
use crate::operations::tournaments::public_pages::tournament_of_page::{
    format_of_page, heading_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// How the teams of the group found by `group`, its slug, of the tournament of the website being
/// read found at `address`, now or before, stand. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicGroupOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-tests".
    pub address: String,
    /// The group's slug, as "block-a".
    pub group: String,
}

/// How the teams of a group stand, answered as the tournament's summary is, of the group's teams
/// and tests alone, with the group and its tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupToRead {
    /// The group's teams as the summary answers the tournament's.
    pub summary: TeamSummaryToRead,
    /// The group, by its name as the first of its tests says it, and its slug.
    pub group: GroupOfTest,
    /// The group's tests in use, in the tournament's order, for its page to offer.
    pub tests: Vec<CompetitionOfTournament>,
}

impl Query for PublicGroupOfTournament {
    type Answer = GroupToRead;
}

/// What a group's page is read by: the read models alone, as the team summary is.
pub struct PublicGroupOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicGroupOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicGroupOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicGroupOfTournamentHandler {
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

/// A slug no group of the tournament's tests in use makes is refused as
/// `PublicGroupOfTournament.NoSuchGroup`; a Standard tournament as
/// `PublicGroupOfTournament.NotPlayedByTeams`; and an address no tournament of the website has
/// been found at, or an archived tournament's, as `PublicGroupOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicGroupOfTournamentHandler {
    type Query = PublicGroupOfTournament;

    async fn handle(&self, query: &PublicGroupOfTournament) -> Result<GroupToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicGroupOfTournament.NoSuchTournament",
        )
        .await?;
        if !format_of_page(&tournament)?.is_team_format() {
            return Err(Box::new(Refused::new(
                "PublicGroupOfTournament.NotPlayedByTeams",
                "The tournament is not played by teams.",
            )));
        }

        // Tests whose groups make the same slug are one group, since they would be found at the
        // same address, named as the first of them says it.
        let in_group = |group: Option<&str>| group == Some(query.group.as_str());
        let tests: Vec<CompetitionOfTournament> = tournament
            .competitions
            .iter()
            .filter(|competition| {
                in_group(competition.group.as_ref().map(|group| group.slug.as_str()))
            })
            .cloned()
            .collect();
        let Some(group) = tests.first().and_then(|test| test.group.clone()) else {
            return Err(Box::new(Refused::new(
                "PublicGroupOfTournament.NoSuchGroup",
                "The tournament has no such group.",
            )));
        };

        let kept = teams_to_stand(self.pages.as_ref(), self.games.as_ref(), &tournament).await?;
        // The teams that play in one of the group's tests in use, and no others.
        let teams_in_group: HashSet<&str> = kept
            .tests
            .iter()
            .filter(|test| in_group(test.group.as_deref()))
            .flat_map(|test| [test.first_team.as_str(), test.second_team.as_str()])
            .collect();
        let standings = standings_of(&tournament, &kept, |test| in_group(test.group.as_deref()))?;
        Ok(GroupToRead {
            summary: TeamSummaryToRead {
                tournament: heading_of(
                    &tournament,
                    self.notes.as_ref(),
                    self.commentaries.as_ref(),
                )
                .await?,
                teams: standings
                    .teams
                    .into_iter()
                    .filter(|team| teams_in_group.contains(team.id.as_str()))
                    .collect(),
                best_of_more_than_one: standings.best_of_more_than_one,
                ranked: standings
                    .ranked
                    .into_iter()
                    .filter(|id| teams_in_group.contains(id.as_str()))
                    .collect(),
                // As the group's teams were ranked, so that the order is never one no column
                // explains.
                shows_nets: standings.shows_nets,
            },
            group,
            tests,
        })
    }
}
