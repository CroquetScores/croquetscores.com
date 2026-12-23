//! A competition of a tournament, as an app is told of it
//! (`competition_of_tournament_for_apps.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_contents::{
    CompetitionHead, CompetitionOfApps, TournamentContents,
};

/// The competition `competition` of the tournament `tournament`, both by their ids as they are
/// written, of the website being read. For anybody, so it names nobody.
#[derive(Debug)]
pub struct CompetitionOfTournamentForApps {
    /// The website being read, by its host.
    pub website: String,
    /// The tournament, by its id as it is written.
    pub tournament: String,
    /// The competition, by its id as it is written.
    pub competition: String,
}

/// A competition as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionToTell {
    /// Who it is.
    pub competition: CompetitionHead,
    /// Where its page is on the public site, as "2026/ac/spring-open/competitions/block-a".
    pub address: String,
    /// The rounds a block is played in, as many times as each two of its players meet, which no
    /// other kind is.
    pub rounds: Option<u64>,
}

impl Query for CompetitionOfTournamentForApps {
    type Answer = CompetitionToTell;
}

/// What a competition is answered by, asked of the read model that keeps what is in a tournament
/// and of nothing else.
pub struct CompetitionOfTournamentForAppsHandler {
    contents: Arc<dyn TournamentContents>,
}

impl std::fmt::Debug for CompetitionOfTournamentForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionOfTournamentForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl CompetitionOfTournamentForAppsHandler {
    /// Answering from what `contents` keeps.
    #[must_use]
    pub fn new(contents: Arc<dyn TournamentContents>) -> Self {
        Self { contents }
    }
}

#[async_trait]
impl QueryHandler for CompetitionOfTournamentForAppsHandler {
    type Query = CompetitionOfTournamentForApps;

    // The website is not read as a website first, as most queries of a website's are: one there
    // is not has no tournaments, and an app that mistyped an address has no use for a finer
    // answer than that there is no such tournament. So is an id that is none, an archived
    // tournament or competition, and a competition of another tournament.
    async fn handle(
        &self,
        query: &CompetitionOfTournamentForApps,
    ) -> Result<CompetitionToTell, Failure> {
        match self
            .contents
            .competition(&query.website, &query.tournament, &query.competition)
            .await?
        {
            CompetitionOfApps::NoTournament => Err(Box::new(Refused::new(
                "CompetitionOfTournamentForApps.NoSuchTournament",
                "There is no such tournament.",
            ))),
            CompetitionOfApps::NoCompetition => Err(Box::new(Refused::new(
                "CompetitionOfTournamentForApps.NoSuchCompetition",
                "There is no such competition.",
            ))),
            CompetitionOfApps::Competition {
                head,
                address,
                rounds,
            } => Ok(CompetitionToTell {
                competition: head,
                address,
                rounds,
            }),
        }
    }
}
