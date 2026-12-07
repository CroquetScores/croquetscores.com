//! The archived tournaments of a website for an app, a page at a time, each with when it was
//! archived (`tournaments_archived.feature`). Answered in the terms of a year's tournaments for an
//! app (`tournaments_for_apps.rs`), so that an app reads both the same way.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::{Website, WebsiteError};

use crate::failure::Failure;
use crate::operations::tournaments::tournaments_for_apps::MOST_IN_A_PAGE;
use crate::query::Query;
use crate::query_handler::QueryHandler;

// The largest whole number a request's number counts exactly, which is as far as the TypeScript
// site's check of a whole number goes; one beyond it is refused as not whole, as it is there.
const LARGEST_WHOLE: f64 = 9_007_199_254_740_991.0;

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

/// One page of the archived tournaments, and what an app needs to ask for the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentsArchivedPage {
    /// The tournaments on the page.
    pub tournaments: Vec<TournamentArchived>,
    /// How many there are in all, on every page.
    pub total: usize,
    /// The page it is.
    pub page: usize,
    /// What the page was held to: no more than was asked for, and no more than
    /// `MOST_IN_A_PAGE`.
    pub page_size: usize,
    /// The page after this one, or nothing where this is the last.
    pub next: Option<usize>,
    /// When the latest of all of them was archived, on every page, so that every page says the
    /// same of whether the list has changed. Nothing where there are none.
    pub changed_at: Option<ReadOnlyDate>,
}

impl Query for TournamentsArchived {
    type Answer = TournamentsArchivedPage;
}

/// What asking for the archived tournaments is done by.
pub struct TournamentsArchivedHandler {
    archived: Arc<dyn ArchivedTournaments>,
}

impl TournamentsArchivedHandler {
    /// Asking `archived` for the archived tournaments.
    #[must_use]
    pub fn new(archived: Arc<dyn ArchivedTournaments>) -> Self {
        Self { archived }
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

fn is_whole(number: f64) -> bool {
    number.is_finite() && number.fract() == 0.0 && number.abs() <= LARGEST_WHOLE
}

// Each refused in the order the TypeScript site checks them, so that a request wrong in two ways is
// told the same of it by both.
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

    // The page and its size are whole, positive and no larger than `LARGEST_WHOLE` once they are
    // past the checks, so making them integers loses nothing where a `usize` is 64 bits, as it is
    // on every machine the site is built for.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    async fn handle(&self, query: &TournamentsArchived) -> Result<TournamentsArchivedPage, Failure> {
        checked(query)?;
        let website = Website::from(&query.website).map_err(WebsiteError::code)?;
        let page = query.page as usize;
        let page_size = (query.page_size as usize).min(MOST_IN_A_PAGE);
        // Saturating, since a page far past the last is still a page of none and not a failure.
        let first = (page - 1).saturating_mul(page_size);
        let answered = self
            .archived
            .archived_since(website, query.archived_since, first, page_size)
            .await?;
        let next = (first.saturating_add(page_size) < answered.total).then_some(page + 1);
        Ok(TournamentsArchivedPage {
            tournaments: answered.tournaments,
            total: answered.total,
            page,
            page_size,
            next,
            changed_at: answered.latest,
        })
    }
}
