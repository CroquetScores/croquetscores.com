//! The tournaments that have come into another year than the one they were in
//! (`tournaments_changed_year.feature`). Nothing is written here: `tournament_years` is kept by
//! `TournamentsByAddress`, which sees every address a tournament is given.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournaments_changed_year::{
    TournamentYearChanged, TournamentYearChanges as Asked,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentYearChanges {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentYearChanges {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentYearChanges")
            .finish_non_exhaustive()
    }
}

impl TournamentYearChanges {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl Asked for TournamentYearChanges {
    // The moment asked about is compared with what is kept to the microsecond, as the TypeScript
    // read model compares it, so it is bound as the text that moment is written as. When each came
    // into its year is read as milliseconds, as a moment is held, and the microseconds Postgres
    // keeps dropped rather than rounded, as the TypeScript site's driver drops them, so that both
    // say the same moment to an app.
    /// Those on `website` that have come into another year than the one they were in, after `since`
    /// where that is given, the first to come into it first, and those that came into it at the
    /// same moment by their ids, so that a list cut into pages cuts it in the same place each time.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn changed_year(
        &self,
        website: Website,
        since: Option<ReadOnlyDate>,
    ) -> Result<Vec<TournamentYearChanged>, Failure> {
        let rows: Vec<(String, i32, i32, i64)> = sqlx::query_as(
            "select y.tournament_id, y.previous_year, y.year,
                    floor(extract(epoch from y.changed_at) * 1000)::bigint
               from tournament_years y
               join tournaments t on t.tournament_id = y.tournament_id
              where t.website = $1 and not t.archived
                and y.previous_year is not null
                and ($2::timestamptz is null or y.changed_at > $2::timestamptz)
              order by y.changed_at, y.tournament_id",
        )
        .bind(website.host())
        .bind(since.map(ReadOnlyDate::to_iso_string))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(|(tournament_id, previous_year, new_year, changed_at)| {
                Ok(TournamentYearChanged {
                    tournament_id,
                    previous_year,
                    new_year,
                    changed_at: ReadOnlyDate::from_millis(changed_at).map_err(as_refusal)?,
                })
            })
            .collect()
    }
}
