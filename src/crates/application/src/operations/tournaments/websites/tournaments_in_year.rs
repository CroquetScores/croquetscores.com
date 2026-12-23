//! The tournaments starting in a year, or in a month of it, for the year's page
//! (`tournaments_in_year.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite, filter_for,
};

// The years a tournament's address holds, four digits with the first not a nought, which are the
// only years a tournament can start in. Asked here as well as by the year's page, which takes no
// other from its address, since a year outside them is no day Postgres can ask for, and asking
// would fail rather than answer none.
const EARLIEST_YEAR: f64 = 1000.0;
const LATEST_YEAR: f64 = 9999.0;

/// The tournaments of the website being read that start in `year`, or in its `month` from 1 to 12
/// where one is given, narrowed by what the reader `chose`. For anybody, so it names nobody. The
/// year and the month are numbers as a request gives them, so that one that is not whole is refused
/// rather than rounded.
#[derive(Debug)]
pub struct TournamentsInYear {
    /// The website being read, by its host.
    pub website: String,
    /// The year.
    pub year: f64,
    /// What the reader chose to narrow them by.
    pub chose: FilterChosen,
    /// The month of the year, from 1 to 12, or nothing for the whole year.
    pub month: Option<f64>,
}

impl Query for TournamentsInYear {
    type Answer = Vec<TournamentOfWebsite>;
}

/// What asking for a year's tournaments is done by.
pub struct TournamentsInYearHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for TournamentsInYearHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsInYearHandler")
            .finish_non_exhaustive()
    }
}

impl TournamentsInYearHandler {
    /// Asking `by_website` for a year's tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

// Whether `number` is a whole number, as a year or a month has to be.
fn is_whole(number: f64) -> bool {
    number.is_finite() && number.fract() == 0.0
}

// The last day of `month` of `year`, by the Gregorian calendar's rule for a leap year, written out
// here since the domain's moments have no calendar arithmetic to ask.
fn last_day_of(year: i64, month: i64) -> i64 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Asked as the days from the year's first to its last, which the read model already answers, a
/// tournament's year being the year of the day it starts. A month is the days from its first to its
/// last in the same way.
#[async_trait]
impl QueryHandler for TournamentsInYearHandler {
    type Query = TournamentsInYear;

    // The year and the month are whole numbers within their bounds once they are past the checks,
    // so making them integers loses nothing.
    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`).
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the year and the month are whole and in bounds once past the checks"
    )]
    async fn handle(&self, query: &TournamentsInYear) -> Result<Vec<TournamentOfWebsite>, Failure> {
        if !is_whole(query.year) {
            return Err(refused(
                "TournamentsInYear.YearNotWhole",
                "The year is not a whole number.",
            ));
        }
        if !(EARLIEST_YEAR..=LATEST_YEAR).contains(&query.year) {
            return Err(refused(
                "TournamentsInYear.YearOutOfRange",
                "No tournament can start in that year.",
            ));
        }
        if let Some(month) = query.month {
            if !is_whole(month) {
                return Err(refused(
                    "TournamentsInYear.MonthNotWhole",
                    "The month is not a whole number.",
                ));
            }
            if !(1.0..=12.0).contains(&month) {
                return Err(refused(
                    "TournamentsInYear.MonthOutOfRange",
                    "There is no such month.",
                ));
            }
        }
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let year = query.year as i64;
        let (first, last) = match query.month.map(|month| month as i64) {
            None => (format!("{year:04}-01-01"), format!("{year:04}-12-31")),
            Some(month) => (
                format!("{year:04}-{month:02}-01"),
                format!("{year:04}-{month:02}-{:02}", last_day_of(year, month)),
            ),
        };
        let filter = filter_for(website, &query.chose, "TournamentsInYear.NoSuchCountry")?;
        self.by_website
            .starting_between(website, &first, &last, &filter)
            .await
    }
}
