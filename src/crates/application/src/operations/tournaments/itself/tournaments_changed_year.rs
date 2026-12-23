//! The tournaments of a website that have come into another year than the one they were in, for an
//! app, a page at a time (`tournaments_changed_year.feature`). Answered in the terms of a year's
//! tournaments (`tournaments_for_apps`), so that an app reads both the same way.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::for_apps::tournaments_for_apps::{
    TournamentsForAppsPage, is_whole, page_of, refused,
};

/// A tournament that has come into another year than the one it was in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentYearChanged {
    /// The tournament's id.
    pub tournament_id: String,
    /// The year it was in before it came into the one it is in now.
    pub previous_year: i32,
    /// The year it is in now.
    pub new_year: i32,
    /// When it came into the year it is in now.
    pub changed_at: ReadOnlyDate,
}

/// The tournaments of a website as the read model keeps their years. None of them archived, as an
/// archived tournament is in no year's list.
#[async_trait]
pub trait TournamentYearChanges: Send + Sync + 'static {
    /// Those on `website` that have come into another year than the one they were in, after
    /// `since` where that is given, the first to come into it first, and those that came into it
    /// at the same moment by their ids, so that a list cut into pages cuts it in the same place
    /// each time.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn changed_year(
        &self,
        website: Website,
        since: Option<ReadOnlyDate>,
    ) -> Result<Vec<TournamentYearChanged>, Failure>;
}

/// The tournaments of the website being read that have come into another year than the one they
/// were in, after `changed_since` where that is given, page `page` of pages of `page_size`. For
/// anybody, so it names nobody. The page and its size are numbers as a request gives them, so that
/// one that is not whole is refused rather than rounded.
#[derive(Debug)]
pub struct TournamentsChangedYear {
    /// The website being read, by its host.
    pub website: String,
    /// The moment the tournaments answered came into their year after, or nothing for all of them.
    pub changed_since: Option<ReadOnlyDate>,
    /// The page, counted from 1.
    pub page: f64,
    /// How many a page is to hold, held to the most a page of a year's tournaments holds.
    pub page_size: f64,
}

impl Query for TournamentsChangedYear {
    type Answer = TournamentsForAppsPage<TournamentYearChanged>;
}

/// What asking for the tournaments that changed year is done by.
pub struct TournamentsChangedYearHandler {
    years: Arc<dyn TournamentYearChanges>,
}

impl std::fmt::Debug for TournamentsChangedYearHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsChangedYearHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsChangedYearHandler {
    /// Asking `years` for the tournaments that changed year.
    #[must_use]
    pub fn new(years: Arc<dyn TournamentYearChanges>) -> Self {
        Self { years }
    }
}

// Each refused in a fixed order, so that a request wrong in two ways is always told the same of it.
fn checked(query: &TournamentsChangedYear) -> Result<(), Failure> {
    if !is_whole(query.page) {
        return Err(refused(
            "TournamentsChangedYear.PageNotWhole",
            "The page is not a whole number.",
        ));
    }
    if query.page < 1.0 {
        return Err(refused(
            "TournamentsChangedYear.PageOutOfRange",
            "There is no such page.",
        ));
    }
    if !is_whole(query.page_size) {
        return Err(refused(
            "TournamentsChangedYear.PageSizeNotWhole",
            "The page size is not a whole number.",
        ));
    }
    if query.page_size < 1.0 {
        return Err(refused(
            "TournamentsChangedYear.PageSizeOutOfRange",
            "A page cannot hold none.",
        ));
    }
    Ok(())
}

/// Paged here and not by the read model, as a year's tournaments are, since the total and when the
/// list last changed both need every one that matches. Only a tournament that has been moved to
/// another year is one, which is few beside the tournaments there are.
#[async_trait]
impl QueryHandler for TournamentsChangedYearHandler {
    type Query = TournamentsChangedYear;

    // The page and its size are whole, positive and no larger than the largest whole number a
    // request's number counts exactly once they are past the checks, so making them integers loses
    // nothing where a `usize` is 64 bits, as it is on every machine the site is built for.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole, positive and in bounds once past the checks"
    )]
    async fn handle(
        &self,
        query: &TournamentsChangedYear,
    ) -> Result<TournamentsForAppsPage<TournamentYearChanged>, Failure> {
        checked(query)?;
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let all = self
            .years
            .changed_year(website, query.changed_since)
            .await?;
        let changed_at = all.iter().map(|each| each.changed_at).max();
        Ok(page_of(
            all,
            query.page as usize,
            query.page_size as usize,
            changed_at,
        ))
    }
}
