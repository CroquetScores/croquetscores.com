//! The tournaments of each website, asked across the sites (`tournaments_by_website.feature`).
//!
//! It keeps nothing of its own: the tournaments are held once for every list of them
//! (`tournaments`), and are put together when asked. Only the question the administrator's list of
//! tournaments in unlisted countries asks is here so far; the home page's come with its own.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    TournamentOfWebsite, TournamentsByWebsite as Asked,
};

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentsByWebsite {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentsByWebsite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsByWebsite")
            .finish_non_exhaustive()
    }
}

impl TournamentsByWebsite {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    bool,
    bool,
);

#[async_trait]
impl Asked for TournamentsByWebsite {
    async fn with_sports(&self) -> Result<Vec<TournamentOfWebsite>, Failure> {
        // The days as text, since a day is what is kept.
        let rows: Vec<Row> = sqlx::query_as(
            "select t.tournament_id, t.name,
                    to_char(t.starts, 'YYYY-MM-DD'), to_char(t.finishes, 'YYYY-MM-DD'),
                    t.country, t.region, t.sport, t.address, t.national, t.international
               from tournaments t
              where not t.archived
              order by t.starts, t.name",
        )
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    name,
                    starts,
                    finishes,
                    country,
                    region,
                    sport,
                    address,
                    national,
                    international,
                )| {
                    TournamentOfWebsite {
                        id,
                        name,
                        starts,
                        finishes,
                        country,
                        region,
                        sport,
                        address,
                        national,
                        international,
                    }
                },
            )
            .collect())
    }
}
