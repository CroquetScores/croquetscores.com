//! A tournament as an app is told of it (`tournament_for_apps.feature`), asked of the read models
//! that keep what is in a tournament and so of nothing else: not of the events, and not of the
//! tournament as they would rebuild it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_contents::{
    TournamentContents, TournamentForAppsRead,
};

/// The tournament `tournament`, by its id as it is written, of the website being read, for an
/// app. For anybody, so it names nobody.
#[derive(Debug)]
pub struct TournamentForApps {
    /// The website being read, by its host.
    pub website: String,
    /// The tournament asked for, by its id as it is written.
    pub tournament: String,
}

impl Query for TournamentForApps {
    type Answer = TournamentForAppsRead;
}

/// What asking for a tournament for an app is done by.
pub struct TournamentForAppsHandler {
    contents: Arc<dyn TournamentContents>,
}

impl std::fmt::Debug for TournamentForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentForAppsHandler {
    /// Asking `contents` for the tournament.
    #[must_use]
    pub fn new(contents: Arc<dyn TournamentContents>) -> Self {
        Self { contents }
    }
}

/// A tournament there is not, one on another website, one archived and what is no id at all are
/// refused alike, as the read model answers nothing for each, since an app that mistyped an
/// address has no use for a finer answer. The website is not read as a website first: one there
/// is not has no tournaments, and is refused as having none.
#[async_trait]
impl QueryHandler for TournamentForAppsHandler {
    type Query = TournamentForApps;

    async fn handle(&self, query: &TournamentForApps) -> Result<TournamentForAppsRead, Failure> {
        self.contents
            .tournament(&query.website, &query.tournament)
            .await?
            .ok_or_else(|| {
                Box::new(Refused::new(
                    "TournamentForApps.NoSuchTournament",
                    "There is no such tournament.",
                )) as Failure
            })
    }
}
