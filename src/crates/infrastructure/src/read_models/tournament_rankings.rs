//! What the rankings file takes of a tournament that no page's own data says. It keeps nothing
//! itself: it asks what the tournaments' read model and `TournamentContents` keep, in the request
//! that asks it (`public_rankings_of_tournament.feature`).
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::its_competitions::tournament_rankings::{
    CompetitionToRank, TournamentRankings as Asked, TournamentToRank,
};

use crate::database::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentRankings {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentRankings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentRankings")
            .finish_non_exhaustive()
    }
}

impl TournamentRankings {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

type CompetitionRow = (
    String,
    String,
    String,
    bool,
    Option<i32>,
    Option<String>,
    bool,
);

#[async_trait]
impl Asked for TournamentRankings {
    /// The tournament `tournament`, or nothing where there is none.
    async fn tournament(&self, tournament: &str) -> Result<Option<TournamentToRank>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let found: Option<(Option<String>,)> =
            sqlx::query_as("select region from tournaments where tournament_id = $1")
                .bind(tournament)
                .fetch_optional(&mut *connection.get())
                .await?;
        let Some((region,)) = found else {
            return Ok(None);
        };
        let competitions: Vec<CompetitionRow> = sqlx::query_as(
            "select c.competition_id, n.name, c.kind, c.world_rankings, c.best_of, c.tie_break,
                    c.advantage
               from competitions c
               join competition_names n on n.competition_id = c.competition_id
              where c.tournament_id = $1 and not c.archived and c.kind is not null
              order by c.position, c.competition_id",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        // An archived player is named too, since a game they played still is.
        let names: Vec<(String, String)> = sqlx::query_as(
            "select player_id, world_ranking_name from tournament_players
              where tournament_id = $1
             union all
             select p.player_id, p.world_ranking_name from tournament_team_players p
               join tournament_teams t on t.team_id = p.team_id
              where t.tournament_id = $1",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        Ok(Some(TournamentToRank {
            region,
            competitions: competitions
                .into_iter()
                .map(
                    |(id, name, kind, world_rankings, best_of, tie_break, advantage)| {
                        // Only a block's winner is worked out by its rules, so only a block's are read.
                        let block = kind == "block";
                        Ok(CompetitionToRank {
                            id,
                            name,
                            world_rankings,
                            best_of: if block {
                                best_of.map(u32::try_from).transpose()?
                            } else {
                                None
                            },
                            tie_break: if block { tie_break } else { None },
                            advantage,
                            kind,
                        })
                    },
                )
                .collect::<Result<_, Failure>>()?,
            names: names.into_iter().collect(),
        }))
    }
}
