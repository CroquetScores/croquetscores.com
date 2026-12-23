//! What is asked of the read model that keeps the standings of blocks and Swisses, so that they
//! are worked out once, when a competition changes, and not by each page that shows them. The
//! application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// One player's line of the standings of a block or a Swiss, as it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingRead {
    /// The id the competition gives the player, which its games name them by.
    pub entry_id: String,
    /// The tournament's player they are, as their id is written.
    pub tournament_player_id: String,
    /// Where they are shown, the first being 1, those who have withdrawn last.
    pub rank: i64,
    /// Matches decided in a block, and games played in a Swiss.
    pub played: i64,
    /// Matches won in a block, and games won in a Swiss.
    pub won: i64,
    /// Matches lost, in a block only: a Swiss says nothing of matches lost.
    pub lost: Option<i64>,
    /// Games won, in a block only.
    pub games_won: Option<i64>,
    /// Games won less games lost, in a block only.
    pub net_games: Option<i64>,
    /// Points scored less points scored against.
    pub net_hoops: i64,
    /// Whether they have withdrawn from the competition.
    pub withdrawn: bool,
    /// Their place, the first being 1, or nothing where they have none.
    pub place: Option<i64>,
    /// Whether others hold the same place.
    pub shared: bool,
}

/// The standings of a competition as they are read, best first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StandingsKept {
    /// A line for each of its players.
    pub standings: Vec<StandingRead>,
    /// Whether any two players who have not withdrawn are level on the share of their decided
    /// matches they have won: a block's only.
    pub level_on_matches_won: bool,
}

/// The standings of each block and Swiss, kept in step with every append.
#[async_trait]
pub trait CompetitionStandings: Send + Sync + 'static {
    /// The standings kept of the competition `competition`, as its id is written: nothing is kept
    /// of one that is not a block or a Swiss, and no line for a player who is not there.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn standings_kept(&self, competition: &str) -> Result<StandingsKept, Failure>;
}
