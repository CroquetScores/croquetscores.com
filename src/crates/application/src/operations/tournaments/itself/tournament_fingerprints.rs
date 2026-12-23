//! A mark for each tournament of a website, so that whoever copies the tournaments somewhere can
//! tell which have changed since they last did (`cli/export_tournaments.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::{
    TournamentFingerprint, TournamentsByWebsite,
};

/// A mark for each tournament of the website, none archived, that changes whenever anything is
/// kept of the tournament or of any of its competitions, and not otherwise. It is made of what was
/// kept and not of when, since a moment says nothing of something kept at the same time as another,
/// or kept by a slow transaction after a later one.
#[derive(Debug)]
pub struct TournamentFingerprints {
    /// The website, by its host.
    pub website: String,
}

impl Query for TournamentFingerprints {
    type Answer = Vec<TournamentFingerprint>;
}

/// What asking for the marks is done by.
pub struct TournamentFingerprintsHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentFingerprintsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentFingerprintsHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentFingerprintsHandler {
    /// Asking `by_website` for the marks.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

#[async_trait]
impl QueryHandler for TournamentFingerprintsHandler {
    type Query = TournamentFingerprints;

    async fn handle(
        &self,
        query: &TournamentFingerprints,
    ) -> Result<Vec<TournamentFingerprint>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        self.by_website.fingerprints_of(website).await
    }
}
