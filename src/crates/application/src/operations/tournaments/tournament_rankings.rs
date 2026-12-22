//! What the rankings file asks of the read models beyond what every page of a tournament asks
//! (`tournament_pages.rs`): the region it is played in, which of its competitions count towards
//! the world rankings, the rules a block's winner is worked out by, and what the world rankings
//! call each player
//! (`public_rankings_of_tournament.feature`). The application names what it asks; the
//! infrastructure keeps the answer.

use std::collections::HashMap;

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// A competition in use, as the rankings take it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionToRank {
    /// What the competition is kept by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// "block", "swiss", "knockout" or "test".
    pub kind: String,
    /// Whether it counts towards the world rankings, as it says for itself.
    pub world_rankings: bool,
    /// What each of a block's matches is the best of, which its winner is worked out by; nothing
    /// for a block whose rules are not kept yet, and for any other competition.
    pub best_of: Option<u32>,
    /// A block's tie break, by its code; nothing where its rules are not kept yet, and for any other
    /// competition.
    pub tie_break: Option<String>,
    /// Whether it is played as Advantage Golf Croquet, whose block counts the net SF% carried
    /// forward in place of the hoops.
    pub advantage: bool,
}

/// What the rankings of a tournament are made of, besides its games and what its pages say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentToRank {
    /// The code of the region it is played in, which is nothing where it has none.
    pub region: Option<String>,
    /// Its competitions in use, in the tournament's order.
    pub competitions: Vec<CompetitionToRank>,
    /// Each player by the id a game names them by, which is a tournament player's and a team
    /// player's, to the name the world rankings know them by, which is their name where none was
    /// given. An archived player is named too, since a game they played still is.
    pub names: HashMap<String, String>,
}

/// What the rankings of a tournament are read of.
#[async_trait]
pub trait TournamentRankings: Send + Sync {
    /// The tournament `tournament`, or nothing where there is none.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn tournament(&self, tournament: &str) -> Result<Option<TournamentToRank>, Failure>;
}
