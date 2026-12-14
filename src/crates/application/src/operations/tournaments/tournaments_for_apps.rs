//! A year's tournaments for an app, a page at a time, each with when it last changed
//! (`tournaments_for_apps.feature`). The tournaments that changed year and the archived are
//! answered in the same terms, so the page and what it holds are public for them to answer with,
//! and the page is cut here for the year's and the changed years'.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentChanged, TournamentsByWebsite, filter_for,
};
use crate::query::Query;
use crate::query_handler::QueryHandler;

/// The most tournaments an answer holds, whatever was asked for.
pub const MOST_IN_A_PAGE: usize = 100;

// The years a tournament's address holds, four digits with the first not a nought, which are the
// only years a tournament can start in (tournaments_in_year.rs says why they are asked here).
const EARLIEST_YEAR: f64 = 1000.0;
const LATEST_YEAR: f64 = 9999.0;

// The largest whole number a request's number counts exactly, which is as far as the TypeScript
// site's check of a whole number goes; one beyond it is refused as not whole, as it is there.
const LARGEST_WHOLE: f64 = 9_007_199_254_740_991.0;

/// The tournaments of the website being read that start in `year`, of `sport` where one is given,
/// and changed after `changed_since` where that is, page `page` of pages of `page_size`. For
/// anybody, so it names nobody. The year, the page and its size are numbers as a request gives
/// them, so that one that is not whole is refused rather than rounded.
#[derive(Debug)]
pub struct TournamentsForApps {
    /// The website being read, by its host.
    pub website: String,
    /// The year.
    pub year: f64,
    /// The sport's code, or nothing for every sport.
    pub sport: Option<String>,
    /// The moment the tournaments answered changed after, or nothing for all of them.
    pub changed_since: Option<ReadOnlyDate>,
    /// The page, counted from 1.
    pub page: f64,
    /// How many a page is to hold, held to `MOST_IN_A_PAGE`.
    pub page_size: f64,
}

/// One page of a year's tournaments, and what an app needs to ask for the next. The changed years
/// are answered in the same terms, with what is said of each tournament there in place of
/// `TournamentChanged`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentsForAppsPage<T = TournamentChanged> {
    /// The tournaments on the page.
    pub tournaments: Vec<T>,
    /// How many there are in all, on every page.
    pub total: usize,
    /// The page it is.
    pub page: usize,
    /// What the page was held to: no more than was asked for, and no more than
    /// `MOST_IN_A_PAGE`.
    pub page_size: usize,
    /// The page after this one, or nothing where this is the last.
    pub next: Option<usize>,
    /// When the latest of all of them last changed, on every page, so that every page of a list
    /// says the same of whether the list has changed. Nothing where there are none.
    pub changed_at: Option<ReadOnlyDate>,
}

impl Query for TournamentsForApps {
    type Answer = TournamentsForAppsPage;
}

/// What asking for a year's tournaments for an app is done by.
pub struct TournamentsForAppsHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentsForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsForAppsHandler {
    /// Asking `by_website` for a year's tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

pub(crate) fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

pub(crate) fn is_whole(number: f64) -> bool {
    number.is_finite() && number.fract() == 0.0 && number.abs() <= LARGEST_WHOLE
}

// Each refused in the order the TypeScript site checks them, so that a request wrong in two ways is
// told the same of it by both.
fn checked(query: &TournamentsForApps) -> Result<(), Failure> {
    if !is_whole(query.year) {
        return Err(refused(
            "TournamentsForApps.YearNotWhole",
            "The year is not a whole number.",
        ));
    }
    if !(EARLIEST_YEAR..=LATEST_YEAR).contains(&query.year) {
        return Err(refused(
            "TournamentsForApps.YearOutOfRange",
            "No tournament can start in that year.",
        ));
    }
    if !is_whole(query.page) {
        return Err(refused(
            "TournamentsForApps.PageNotWhole",
            "The page is not a whole number.",
        ));
    }
    if query.page < 1.0 {
        return Err(refused(
            "TournamentsForApps.PageOutOfRange",
            "There is no such page.",
        ));
    }
    if !is_whole(query.page_size) {
        return Err(refused(
            "TournamentsForApps.PageSizeNotWhole",
            "The page size is not a whole number.",
        ));
    }
    if query.page_size < 1.0 {
        return Err(refused(
            "TournamentsForApps.PageSizeOutOfRange",
            "A page cannot hold none.",
        ));
    }
    Ok(())
}

/// Paged here and not by the read model, since a year has a few hundred tournaments at most, and
/// the total and when the list last changed both need every one that matches, so the read model is
/// asked once for all of them.
#[async_trait]
impl QueryHandler for TournamentsForAppsHandler {
    type Query = TournamentsForApps;

    // The year, the page and its size are whole, positive and no larger than `LARGEST_WHOLE` once
    // they are past the checks, so making them integers loses nothing where a `usize` is 64 bits,
    // as it is on every machine the site is built for.
    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole, positive and in bounds once past the checks"
    )]
    async fn handle(&self, query: &TournamentsForApps) -> Result<TournamentsForAppsPage, Failure> {
        checked(query)?;
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let year = query.year as i64;
        // No country is ever chosen here, so the code for one there is not is never used. It is the
        // year's page's code, as the TypeScript handler passes it.
        let filter = filter_for(
            website,
            &FilterChosen {
                sport: query.sport.clone(),
                ..FilterChosen::default()
            },
            "TournamentsInYear.NoSuchCountry",
        )?;
        let all = self
            .by_website
            .starting_between_with_change(
                website,
                &format!("{year:04}-01-01"),
                &format!("{year:04}-12-31"),
                &filter,
            )
            .await?;
        let matching: Vec<TournamentChanged> = match query.changed_since {
            None => all,
            Some(since) => all
                .into_iter()
                .filter(|each| each.changed_at > since)
                .collect(),
        };
        let changed_at = matching.iter().map(|each| each.changed_at).max();
        Ok(page_of(
            matching,
            query.page as usize,
            query.page_size as usize,
            changed_at,
        ))
    }
}

/// Page `page` of `all`, in pages of `page_size` held to `MOST_IN_A_PAGE`, saying `changed_at` as
/// when the list last changed. `page` is counted from 1, and it and `page_size` have been checked
/// to be at least 1.
pub(crate) fn page_of<T>(
    all: Vec<T>,
    page: usize,
    page_size: usize,
    changed_at: Option<ReadOnlyDate>,
) -> TournamentsForAppsPage<T> {
    let page_size = page_size.min(MOST_IN_A_PAGE);
    // Saturating, since a page far past the last is still a page of none and not a failure.
    let first = (page - 1).saturating_mul(page_size);
    let total = all.len();
    let next = (first.saturating_add(page_size) < total).then_some(page + 1);
    let tournaments = all.into_iter().skip(first).take(page_size).collect();
    TournamentsForAppsPage {
        tournaments,
        total,
        page,
        page_size,
        next,
        changed_at,
    }
}
