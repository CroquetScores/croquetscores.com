//! The archived tournaments of a website for an app, a page at a time, each with when it was
//! archived (`tournaments_archived.feature`). Answered in the terms of a year's tournaments for an
//! app (`tournaments_for_apps.rs`), so that an app reads both the same way, with when the latest
//! was archived as when the list last changed. The page is cut by the read model and not by
//! `page_of`, since a website can have many tournaments archived and anybody may ask.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::for_apps::tournaments_for_apps::{
    MOST_IN_A_PAGE, TournamentsForAppsPage, is_whole, refused,
};

/// The tournaments of the website being read that are archived, and were archived after
/// `archived_since` where that is given, page `page` of pages of `page_size`. For anybody, so it
/// names nobody. The page and its size are numbers as a request gives them, so that one that is
/// not whole is refused rather than rounded.
#[derive(Debug)]
pub struct TournamentsArchived {
    /// The website being read, by its host.
    pub website: String,
    /// The moment the tournaments answered were archived after, or nothing for all of them.
    pub archived_since: Option<ReadOnlyDate>,
    /// The page, counted from 1.
    pub page: f64,
    /// How many a page is to hold, held to `MOST_IN_A_PAGE`.
    pub page_size: f64,
}

/// A tournament that has been archived, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentArchived {
    /// The tournament's id.
    pub tournament_id: String,
    /// When it was archived, the last time it was.
    pub archived_at: ReadOnlyDate,
}

/// What the read model answers of the archived tournaments: one page of them, and how many there
/// are in all and when the latest was archived, which are of all of them and not of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedTournamentsAnswered {
    /// The tournaments asked for.
    pub tournaments: Vec<TournamentArchived>,
    /// How many there are in all.
    pub total: usize,
    /// When the latest of all of them was archived, or nothing where there are none.
    pub latest: Option<ReadOnlyDate>,
}

/// The tournaments of a website that are archived, as the read model keeps them.
#[async_trait]
pub trait ArchivedTournaments: Send + Sync + 'static {
    /// `count` of those on `website` that are archived, after `since` where that is given, the
    /// first archived first, from the `skip`th; and how many there are in all and when the latest
    /// was archived, whichever part is asked for. Done by the store, since a website can have many
    /// tournaments archived and anybody may ask.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn archived_since(
        &self,
        website: Website,
        since: Option<ReadOnlyDate>,
        skip: usize,
        count: usize,
    ) -> Result<ArchivedTournamentsAnswered, Failure>;
}

impl Query for TournamentsArchived {
    type Answer = TournamentsForAppsPage<TournamentArchived>;
}

/// What asking for the archived tournaments is done by.
pub struct TournamentsArchivedHandler {
    archived: Arc<dyn ArchivedTournaments>,
}

impl std::fmt::Debug for TournamentsArchivedHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsArchivedHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsArchivedHandler {
    /// Asking `archived` for the archived tournaments.
    #[must_use]
    pub fn new(archived: Arc<dyn ArchivedTournaments>) -> Self {
        Self { archived }
    }
}

// Each refused in a fixed order, so that a request wrong in two ways is always told the same of it.
fn checked(query: &TournamentsArchived) -> Result<(), Failure> {
    if !is_whole(query.page) {
        return Err(refused(
            "TournamentsArchived.PageNotWhole",
            "The page is not a whole number.",
        ));
    }
    if query.page < 1.0 {
        return Err(refused(
            "TournamentsArchived.PageOutOfRange",
            "There is no such page.",
        ));
    }
    if !is_whole(query.page_size) {
        return Err(refused(
            "TournamentsArchived.PageSizeNotWhole",
            "The page size is not a whole number.",
        ));
    }
    if query.page_size < 1.0 {
        return Err(refused(
            "TournamentsArchived.PageSizeOutOfRange",
            "A page cannot hold none.",
        ));
    }
    Ok(())
}

#[async_trait]
impl QueryHandler for TournamentsArchivedHandler {
    type Query = TournamentsArchived;

    // The page and its size are whole, positive and no larger than the largest whole number a
    // request counts exactly once they are past the checks, so making them integers loses nothing
    // where a `usize` is 64 bits, as it is on every machine the site is built for.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole, positive and in bounds once past the checks"
    )]
    async fn handle(
        &self,
        query: &TournamentsArchived,
    ) -> Result<TournamentsForAppsPage<TournamentArchived>, Failure> {
        checked(query)?;
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let page = query.page as usize;
        let page_size = (query.page_size as usize).min(MOST_IN_A_PAGE);
        // Saturating, since a page far past the last is still a page of none and not a failure.
        let first = (page - 1).saturating_mul(page_size);
        let answered = self
            .archived
            .archived_since(website, query.archived_since, first, page_size)
            .await?;
        let next = (first.saturating_add(page_size) < answered.total).then_some(page + 1);
        Ok(TournamentsForAppsPage {
            tournaments: answered.tournaments,
            total: answered.total,
            page,
            page_size,
            next,
            changed_at: answered.latest,
        })
    }
}
