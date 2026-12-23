//! The tournaments about to start (`upcoming_tournaments.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite, filter_for,
};

// Sixty days from today is the last day a tournament may start on and be answered. A tournament
// already under way is answered until it finishes, if it started no more than two days before
// today: one that has been played longer is left to the recent results, and the list does not
// fill with the tournaments of weeks.
const DAYS_AHEAD: i64 = 60;
const DAYS_BACK: i64 = 2;
const A_DAY: i64 = 86_400_000;

/// The tournaments of the website being read that started in the two days before the day of
/// `at`, the moment the reader asked, and are still being played on it, or start from it to sixty
/// days after it, narrowed by what the reader `chose`. For anybody, so it names nobody.
#[derive(Debug)]
pub struct UpcomingTournaments {
    /// The website being read, by its host.
    pub website: String,
    /// The moment the reader asked, handed down from the edge, since nothing below the web layer
    /// reads a clock.
    pub at: ReadOnlyDate,
    /// What the reader chose to narrow them by.
    pub chose: FilterChosen,
}

impl Query for UpcomingTournaments {
    type Answer = Vec<TournamentOfWebsite>;
}

/// What asking for the upcoming tournaments is done by.
pub struct UpcomingTournamentsHandler {
    by_website: Arc<dyn TournamentsByWebsite>,
}

impl std::fmt::Debug for UpcomingTournamentsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpcomingTournamentsHandler")
            .finish_non_exhaustive()
    }
}

impl UpcomingTournamentsHandler {
    /// Asking `by_website` for the tournaments.
    #[must_use]
    pub fn new(by_website: Arc<dyn TournamentsByWebsite>) -> Self {
        Self { by_website }
    }
}

// The day `days` after the day of `at` in UTC, written as the year, the month and the day, as a
// tournament's days are kept. Whole days are added to the moment and its day read off after, so
// its time of day never moves the day.
fn day_after(at: ReadOnlyDate, days: i64) -> Result<String, Failure> {
    let written = ReadOnlyDate::from_millis(at.to_millis() + days * A_DAY)
        .map_err(as_refusal)?
        .to_iso_string();
    Ok(written.get(..10).unwrap_or(&written).to_owned())
}

#[async_trait]
impl QueryHandler for UpcomingTournamentsHandler {
    type Query = UpcomingTournaments;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`).
    async fn handle(
        &self,
        query: &UpcomingTournaments,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        let filter = filter_for(website, &query.chose, "UpcomingTournaments.NoSuchCountry")?;
        // Today is the day of the moment in UTC, as a tournament's days are.
        let today = query.at;
        self.by_website
            .underway_or_starting_between(
                website,
                &day_after(today, 0)?,
                &day_after(today, DAYS_AHEAD)?,
                &day_after(today, -DAYS_BACK)?,
                &filter,
            )
            .await
    }
}
