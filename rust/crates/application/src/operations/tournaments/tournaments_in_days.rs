//! The tournaments starting from one day to another, a page at a time
//! (`tournaments_in_days.feature`).

use std::cmp::Ordering;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::by_name_in;
use croquetscores_domain::tournaments::value_objects::tournament_filter::{
    EARLIEST_DAY, LATEST_DAY,
};
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite, filter_for,
};
use crate::query::Query;
use crate::query_handler::QueryHandler;

/// How many tournaments a page holds.
pub const TOURNAMENTS_TO_A_PAGE: usize = 100;

// The largest page a number counts exactly, as the old site's check of a whole number allowed.
const LARGEST_PAGE: f64 = 9_007_199_254_740_991.0;

/// What the list can be sorted by, and which way, as the request names them: the column `date` or
/// `name`, and the order `up` or `down`. Written as the request writes them, so that one that is
/// neither is refused rather than unable to be sent.
#[derive(Debug, Clone)]
pub struct TournamentsSorting {
    /// `date` or `name`.
    pub column: String,
    /// `up` or `down`.
    pub order: String,
}

/// Page `page` of the tournaments of the website being read starting from the first day the reader
/// `chose` to the last, or every one where they chose neither, narrowed by the rest of what they
/// chose. One day alone is the filter's to refuse. For anybody, so it names nobody.
#[derive(Debug)]
pub struct TournamentsInDays {
    /// The website being read, by its host.
    pub website: String,
    /// The page, counted from 1, as a number as a request gives it, so that one that is not whole
    /// is refused rather than rounded.
    pub page: f64,
    /// What the reader chose to narrow them by, the days among it.
    pub chose: FilterChosen,
    /// What the list is sorted by, or nothing for the order it begins in.
    pub sorting: Option<TournamentsSorting>,
    /// The language names are ordered in, as a language tag such as `sv`.
    pub language: String,
}

/// One page of the tournaments in the days asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentsPage {
    /// The tournaments on the page.
    pub tournaments: Vec<TournamentOfWebsite>,
    /// How many tournaments there are in all, over every page.
    pub total: usize,
    /// The number of the last page, which is 1 where there are none.
    pub last_page: usize,
}

impl Query for TournamentsInDays {
    type Answer = TournamentsPage;
}

/// What asking for a page of tournaments is done by.
pub struct TournamentsInDaysHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentsInDaysHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsInDaysHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsInDaysHandler {
    /// Asking `by_website` for the tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

type Comparing = Box<dyn Fn(&TournamentOfWebsite, &TournamentOfWebsite) -> Ordering + Send>;

// How the list is to be ordered, or nothing for the order it begins in. The sorting is asked
// about before the language, so that a request wrong in both is refused for its sorting, and the
// language is asked about however the list is sorted, as the old site asked it. A day is written
// year first, so the writing sorts as the day does; names are ordered as the reader's language
// orders them.
fn ordering_of(query: &TournamentsInDays) -> Result<Option<Comparing>, Failure> {
    let sorting = query
        .sorting
        .as_ref()
        .map(|sorting| {
            let by_name = match sorting.column.as_str() {
                "date" => false,
                "name" => true,
                _ => return Err(no_such_sorting()),
            };
            let up = match sorting.order.as_str() {
                "up" => true,
                "down" => false,
                _ => return Err(no_such_sorting()),
            };
            Ok((by_name, up))
        })
        .transpose()?;
    let by_name = by_name_in(&query.language).map_err(|_| {
        refused(
            "TournamentsInDays.NoSuchLanguage",
            "That is not a language.",
        )
    })?;
    let Some((is_by_name, up)) = sorting else {
        return Ok(None);
    };
    let compare: Comparing = if is_by_name {
        Box::new(move |one, other| by_name(&one.name, &other.name))
    } else {
        Box::new(|one, other| one.starts.cmp(&other.starts))
    };
    Ok(Some(if up {
        compare
    } else {
        Box::new(move |one, other| compare(other, one))
    }))
}

fn no_such_sorting() -> Failure {
    refused(
        "TournamentsInDays.NoSuchSorting",
        "The list cannot be sorted that way.",
    )
}

/// The read model answers every tournament in the days and the pages are cut here, so that every
/// page that asks cuts them in the same places. Asking the database for a page at a time was the
/// other way to do it, and would be the way if a website's tournaments in one range ever outgrew
/// memory.
#[async_trait]
impl QueryHandler for TournamentsInDaysHandler {
    type Query = TournamentsInDays;

    // The page is a whole number of at least one once it is past the check, so making it an
    // integer loses nothing a page could be.
    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the page is whole and at least one once past the check"
    )]
    async fn handle(&self, query: &TournamentsInDays) -> Result<TournamentsPage, Failure> {
        let ordering = ordering_of(query)?;
        if !(1.0..=LARGEST_PAGE).contains(&query.page) || query.page.fract() != 0.0 {
            return Err(refused(
                "TournamentsInDays.NoSuchPage",
                "There is no such page.",
            ));
        }
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let filter = filter_for(website, &query.chose, "TournamentsInDays.NoSuchCountry")?;
        let mut every = self
            .by_website
            .starting_between(
                website,
                filter.first_day().unwrap_or(EARLIEST_DAY),
                filter.last_day().unwrap_or(LATEST_DAY),
                &filter,
            )
            .await?;
        // The whole range is sorted before it is cut, so the first page holds the first of what
        // the reader sorted by. A stable sort leaves rows alike in it in the order the read model
        // gave them, which is by start and then name.
        if let Some(compare) = ordering {
            every.sort_by(|one, other| compare(one, other));
        }
        let total = every.len();
        let from = (query.page as usize - 1).saturating_mul(TOURNAMENTS_TO_A_PAGE);
        Ok(TournamentsPage {
            tournaments: every
                .into_iter()
                .skip(from)
                .take(TOURNAMENTS_TO_A_PAGE)
                .collect(),
            total,
            last_page: total.div_ceil(TOURNAMENTS_TO_A_PAGE).max(1),
        })
    }
}
