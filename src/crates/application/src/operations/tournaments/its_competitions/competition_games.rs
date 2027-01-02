//! What the pages of a tournament ask of the read model that keeps the games of its competitions,
//! so that they ask the events nothing. The application names what it asks; the infrastructure
//! keeps the answer.

use std::collections::HashMap;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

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
/// none was carried. Nothing is kept apart from 0, as the domain keeps it, since a block's grid
/// shows a count carried as 0 and leaves blank one never carried (`tournaments/block/`); the totals
/// count both as 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Carried {
    /// Matches won.
    pub match_wins: Option<i64>,
    /// Matches lost.
    pub match_losses: Option<i64>,
    /// Games won.
    pub game_wins: Option<i64>,
    /// Games lost.
    pub game_losses: Option<i64>,
    /// Hoops scored.
    pub hoops_for: Option<i64>,
    /// Hoops scored against them.
    pub hoops_against: Option<i64>,
    /// Their net SF%, which can be below 0.
    pub net_sf: Option<i64>,
}

/// What a player carries forward as the totals count it, 0 in a count never carried.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counted {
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
    /// Percentage points, 0 in a competition not played as Advantage.
    pub net_sf: i64,
}

impl Carried {
    /// Whether anything is carried, a count of 0 among it.
    #[must_use]
    pub fn carries_anything(&self) -> bool {
        [
            self.match_wins,
            self.match_losses,
            self.game_wins,
            self.game_losses,
            self.hoops_for,
            self.hoops_against,
            self.net_sf,
        ]
        .iter()
        .any(Option::is_some)
    }

    /// Each count as the totals of a competition count it, `advantage` saying whether it is played
    /// as Advantage Golf Croquet. Its net hoops are percentage points, and a hoop carried forward
    /// is worth however many points a target the carry forward does not say makes it, so there
    /// the hoops count for nothing and the net SF% carried forward counts in their place
    /// (`public_pages/public_block_of_tournament/`). Anywhere else it is the other way about, since
    /// percentage points cannot be added to hoops. Both are kept all the same, and count again
    /// should the competition change what it is played as.
    #[must_use]
    pub fn counted(&self, advantage: bool) -> Counted {
        let hoops = |count: Option<i64>| if advantage { 0 } else { count.unwrap_or(0) };
        Counted {
            match_wins: self.match_wins.unwrap_or(0),
            match_losses: self.match_losses.unwrap_or(0),
            game_wins: self.game_wins.unwrap_or(0),
            game_losses: self.game_losses.unwrap_or(0),
            hoops_for: hoops(self.hoops_for),
            hoops_against: hoops(self.hoops_against),
            net_sf: if advantage {
                self.net_sf.unwrap_or(0)
            } else {
                0
            },
        }
    }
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
    async fn games_kept(&self, competition: &str) -> Result<GamesKept, Failure> {
        let mut kept = self.games_kept_of_each(&[competition]).await?;
        Ok(kept.remove(competition).unwrap_or_default())
    }

    /// What is kept of the games of each of `competitions`, by its id as it is written. Every one
    /// asked for is answered, one with nothing kept of it as having no games.
    ///
    /// A page about more than one competition asks this once and not `games_kept` for each, since
    /// this asks the database no more for many than for one.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn games_kept_of_each(
        &self,
        competitions: &[&str],
    ) -> Result<HashMap<String, GamesKept>, Failure>;
}
