//! What the pages of a tournament ask of the read model that keeps the games of its competitions,
//! so that they ask the events nothing. The application names what it asks; the infrastructure
//! keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::Failure;

/// One game of a competition, as it is kept, archived or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameKept {
    /// Its id, as it is written.
    pub id: String,
    /// Who won it, by the id the competition gives its players, or a team player's in a test.
    pub winner: String,
    /// The winner's score as it was typed, such as "26tp".
    pub winner_score: String,
    /// Who lost it, named as the winner is.
    pub loser: String,
    /// The loser's score as it was typed.
    pub loser_score: String,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it is archived.
    pub archived: bool,
    /// Withdrawn itself: played, but counts for nothing.
    pub withdrawn: bool,
    /// When it last changed.
    pub changed_at: ReadOnlyDate,
    /// When it was added, which a change does not move, or nothing for a game kept before it was
    /// held.
    pub added_at: Option<ReadOnlyDate>,
}

/// A player of a competition, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryKept {
    /// The id the competition gives them, which its games name them by.
    pub id: String,
    /// The tournament's player they are, as their id is written.
    pub tournament_player_id: String,
    /// Their order in the competition, lowest first.
    pub order: i64,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
    /// What they bring into the competition from play not scored in it, nothing for a count not
    /// carried.
    pub carried: Carried,
}

/// What a player brings into a competition from play not scored in it, each count nothing where
/// none was carried.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Carried {
    /// Matches won.
    pub match_wins: i64,
    /// Matches lost.
    pub match_losses: i64,
    /// Games won.
    pub game_wins: i64,
    /// Games lost.
    pub game_losses: i64,
    /// Hoops scored.
    pub hoops_for: i64,
    /// Hoops scored against them.
    pub hoops_against: i64,
}

/// What is kept of a competition's games, and of who plays them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GamesKept {
    /// Every game, archived ones among them, in the order they are shown.
    pub games: Vec<GameKept>,
    /// Its players, in its order.
    pub entries: Vec<EntryKept>,
    /// The ids of its players who have withdrawn, in the order they withdrew.
    pub withdrawals: Vec<String>,
    /// The place of each bye of a knockout in its order, lowest first.
    pub byes: Vec<i64>,
    /// A knockout's draw, and nothing for any other competition.
    pub draw: Option<DrawKept>,
}

/// A knockout's draw, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawKept {
    /// How many places its first round has.
    pub places: u32,
    /// What each round's matches are the best of, the first round first.
    pub rounds: Vec<u32>,
    /// Whether its places are filled by the players' orders, as a losers knockout's are.
    pub placed_by_order: bool,
}

/// The games of each competition, kept in step with every append.
#[async_trait]
pub trait CompetitionGames: Send + Sync + 'static {
    /// What is kept of the games of the competition `competition`, as its id is written.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn games_kept(&self, competition: &str) -> Result<GamesKept, Failure>;
}
