//! The tournaments with a player tied to a world ranking player, as the read models of their
//! players hold them (`read_models/tournament_contents.feature`), so that a rename the rankings make is
//! followed into each (`import_world_ranking_players.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_players::TournamentsTiedTo;

use crate::database::unit_of_work::UnitOfWork;

/// The read models of the tournaments' players, on the connection of the request being served.
#[derive(Debug)]
pub struct PostgresTournamentsTiedTo {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresTournamentsTiedTo {
    /// The tournaments over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl TournamentsTiedTo for PostgresTournamentsTiedTo {
    async fn tournaments_tied_to(&self, id: &str) -> Result<Vec<String>, Failure> {
        Ok(sqlx::query_scalar(
            "select tournament_id from tournament_players where world_ranking_player_id = $1
             union
             select t.tournament_id
               from tournament_team_players p
               join tournament_teams t on t.team_id = p.team_id
              where p.world_ranking_player_id = $1
             order by tournament_id",
        )
        .bind(id)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }
}
