//! The world ranking players a name typed may be, and whether the world rankings know it, as the
//! player dialogs ask for them as it is typed (`world_ranking_players_matching.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use crate::ports::world_rankings::world_ranking_players::{
    WorldRankingPlayerNames, WorldRankingPlayerOffered,
};

/// One letter begins the names of thousands of players, so nobody is found for less than two.
const FEWEST_CHARACTERS: usize = 2;

/// As many as can be chosen from at a glance. A manager who has not found their player among them
/// types more.
const MOST_FOUND: usize = 10;

/// The players of the sport `sport` a name typed may be, and whether the world rankings know it.
/// A code that is not a sport with world rankings is refused as
/// `WorldRankingPlayersMatching.NoSuchSport`.
#[derive(Debug)]
pub struct WorldRankingPlayersMatching {
    /// The sport, by its code: `ac` or `gc`.
    pub sport: String,
    /// What was typed, as it was typed.
    pub typed: String,
}

/// What a name typed may be, as a player dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayersMatching {
    /// The players whose names the typing may be the start of, each with their country, so that
    /// two of one name are offered as two.
    pub players: Vec<WorldRankingPlayerOffered>,
    /// Whether what was typed is a name the world rankings know exactly.
    pub known: bool,
}

impl Query for WorldRankingPlayersMatching {
    type Answer = PlayersMatching;
}

/// What finding the players a name may be is done by.
pub struct WorldRankingPlayersMatchingHandler {
    names: Arc<dyn WorldRankingPlayerNames>,
}

impl std::fmt::Debug for WorldRankingPlayersMatchingHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorldRankingPlayersMatchingHandler")
            .finish_non_exhaustive()
    }
}

impl WorldRankingPlayersMatchingHandler {
    /// Finding players among those `names` finds.
    #[must_use]
    pub fn new(names: Arc<dyn WorldRankingPlayerNames>) -> Self {
        Self { names }
    }
}

#[async_trait]
impl QueryHandler for WorldRankingPlayersMatchingHandler {
    type Query = WorldRankingPlayersMatching;

    async fn handle(
        &self,
        query: &WorldRankingPlayersMatching,
    ) -> Result<PlayersMatching, Failure> {
        let Ok(sport) = query.sport.parse::<WorldRankingSport>() else {
            return Err(Box::new(Refused::new(
                "WorldRankingPlayersMatching.NoSuchSport",
                "There are no world ranking players of that sport.",
            )));
        };
        let typed = trim(&query.typed);
        // One after the other: the query has one connection, which runs one statement at a time.
        let players = if typed.chars().count() < FEWEST_CHARACTERS {
            Vec::new()
        } else {
            self.names.beginning(sport, typed, MOST_FOUND).await?
        };
        let known = self.names.has(sport, typed).await?;
        Ok(PlayersMatching { players, known })
    }
}
