//! The tournaments that are archived, and when each was (`tournaments_archived.feature`, in the
//! application's specs).
//!
//! Nothing is written here: the moment is kept in the tournaments' table by `tournaments`, which
//! sees every tournament archived and restored.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournaments_archived::{
    ArchivedTournaments as Asked, ArchivedTournamentsAnswered, TournamentArchived,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct ArchivedTournaments {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for ArchivedTournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArchivedTournaments")
            .finish_non_exhaustive()
    }
}

impl ArchivedTournaments {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// The tournaments of a website that are archived, after a moment where one is given. Compared in
// whole milliseconds, as the moment is answered to an app: a moment kept with microseconds, as one
// clamped to the database's clock or set by a migration is, would otherwise be later than itself as
// it was answered, and be answered again to an app that asks from it. The TypeScript site compares
// the microseconds, and answers such a tournament again.
const ARCHIVED: &str = "website = $1 and archived and archived_at is not null
    and ($2::bigint is null or floor(extract(epoch from archived_at) * 1000)::bigint > $2::bigint)";

// A moment is read as milliseconds, as a moment is held, and the microseconds Postgres keeps
// dropped rather than rounded, as the TypeScript site's driver drops them, so that both say the
// same moment to an app.
fn millis_of(moment: &str) -> String {
    format!("floor(extract(epoch from {moment}) * 1000)::bigint")
}

fn moment_from(milliseconds: i64) -> Result<ReadOnlyDate, Failure> {
    ReadOnlyDate::from_millis(milliseconds).map_err(|failure| as_refusal(failure).into())
}

#[async_trait]
impl Asked for ArchivedTournaments {
    // Counted apart from the page, so that a page past the last still says how many there are and
    // when the latest was.
    /// `count` of those on `website` that are archived, after `since` where that is given, the
    /// first archived first, from the `skip`th; and how many there are in all and when the latest
    /// was archived, whichever part is asked for.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn archived_since(
        &self,
        website: Website,
        since: Option<ReadOnlyDate>,
        skip: usize,
        count: usize,
    ) -> Result<ArchivedTournamentsAnswered, Failure> {
        let since = since.map(ReadOnlyDate::to_millis);
        let (total, latest): (i64, Option<i64>) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select count(*), {}
               from tournaments
              where {ARCHIVED}",
            millis_of("max(archived_at)")
        )))
        .bind(website.host())
        .bind(since)
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        let rows: Vec<(String, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "select tournament_id, {}
               from tournaments
              where {ARCHIVED}
              order by archived_at, tournament_id
              limit $3 offset $4",
            millis_of("archived_at")
        )))
        .bind(website.host())
        .bind(since)
        .bind(i64::try_from(count)?)
        .bind(i64::try_from(skip)?)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(ArchivedTournamentsAnswered {
            tournaments: rows
                .into_iter()
                .map(|(tournament_id, archived_at)| {
                    Ok(TournamentArchived {
                        tournament_id,
                        archived_at: moment_from(archived_at)?,
                    })
                })
                .collect::<Result<_, Failure>>()?,
            total: usize::try_from(total)?,
            latest: latest.map(moment_from).transpose()?,
        })
    }
}
