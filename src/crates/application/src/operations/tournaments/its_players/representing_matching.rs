//! What players have been added representing that a text typed may be the start of, as the player
//! dialog offers it as it is typed (`representing_matching.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::text::trim;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::ports::tournaments::players_representing::PlayersRepresenting;

/// One letter begins too many to choose from, so nothing is found for less than two, as the world
/// ranking players are not.
const FEWEST_CHARACTERS: usize = 2;

/// As many as can be chosen from at a glance. A manager who has not found what they want types
/// more.
const MOST_FOUND: usize = 10;

/// What players represent that `typed` may be the start of.
#[derive(Debug)]
pub struct RepresentingMatching {
    /// What was typed, as it was typed.
    pub typed: String,
}

/// What players represent that a text typed may be the start of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepresentingFound {
    /// Each spelled as it was first kept, in alphabetical order.
    pub representing: Vec<String>,
}

impl Query for RepresentingMatching {
    type Answer = RepresentingFound;
}

/// What finding what players represent is done by.
pub struct RepresentingMatchingHandler {
    players: Arc<dyn PlayersRepresenting>,
}

impl std::fmt::Debug for RepresentingMatchingHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RepresentingMatchingHandler")
            .finish_non_exhaustive()
    }
}

impl RepresentingMatchingHandler {
    /// Finding among what `players` represent.
    #[must_use]
    pub fn new(players: Arc<dyn PlayersRepresenting>) -> Self {
        Self { players }
    }
}

#[async_trait]
impl QueryHandler for RepresentingMatchingHandler {
    type Query = RepresentingMatching;

    async fn handle(&self, query: &RepresentingMatching) -> Result<RepresentingFound, Failure> {
        let typed = trim(&query.typed);
        if typed.chars().count() < FEWEST_CHARACTERS {
            return Ok(RepresentingFound {
                representing: Vec::new(),
            });
        }
        Ok(RepresentingFound {
            representing: self.players.beginning(typed, MOST_FOUND).await?,
        })
    }
}
