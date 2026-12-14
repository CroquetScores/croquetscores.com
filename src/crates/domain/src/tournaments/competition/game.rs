//! A game played in a competition: between two of its players, and counted or not as the
//! competition says.

use super::CompetitionPlayerId;
use super::value_objects::score::Score;
use crate::id::{Id, IdKind};

/// The kind of thing a game's id names: written `game/`, then a uuid.
#[derive(Debug)]
pub struct GameKind;

impl IdKind for GameKind {
    const KIND: &'static str = "game";
}

/// What a game is known by.
pub type GameId = Id<GameKind>;

/// A game in a competition. Its scores are kept as they were typed, with the marks the website
/// gave them when it was played.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    id: GameId,
    winner: CompetitionPlayerId,
    loser: CompetitionPlayerId,
    winner_score: Score,
    loser_score: Score,
    archived: bool,
    withdrawn: bool,
}

impl Game {
    /// A game known by `id`, as it was kept, in use.
    #[must_use]
    pub fn kept(
        id: GameId,
        winner: CompetitionPlayerId,
        loser: CompetitionPlayerId,
        scores: (Score, Score),
    ) -> Self {
        Self {
            id,
            winner,
            loser,
            winner_score: scores.0,
            loser_score: scores.1,
            archived: false,
            withdrawn: false,
        }
    }

    /// The id the game is known by.
    #[must_use]
    pub fn id(&self) -> &GameId {
        &self.id
    }

    /// The player who won it.
    #[must_use]
    pub fn winner(&self) -> &CompetitionPlayerId {
        &self.winner
    }

    /// The player who lost it.
    #[must_use]
    pub fn loser(&self) -> &CompetitionPlayerId {
        &self.loser
    }

    /// The winner's score.
    #[must_use]
    pub fn winner_score(&self) -> &Score {
        &self.winner_score
    }

    /// The loser's score.
    #[must_use]
    pub fn loser_score(&self) -> &Score {
        &self.loser_score
    }

    /// Whether it was drawn: the two scores are level and the winner's is not marked, so neither
    /// player won it. A drawn game is played, and counts in a match, but is won by neither.
    #[must_use]
    pub fn drawn(&self) -> bool {
        !self.winner_score.is_more_than(&self.loser_score) && !self.winner_score.marked()
    }

    /// Whether the game is archived: set aside, so that it counts for nothing.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.archived
    }

    /// Whether the game is withdrawn: taken out of the standings as an archived one is.
    #[must_use]
    pub fn withdrawn(&self) -> bool {
        self.withdrawn
    }

    /// The game, archived.
    #[must_use]
    pub fn archive(&self) -> Self {
        Self {
            archived: true,
            ..self.clone()
        }
    }

    /// The game, no longer archived.
    #[must_use]
    pub fn restore(&self) -> Self {
        Self {
            archived: false,
            ..self.clone()
        }
    }

    /// The game with the players and scores it is corrected to, keeping whether it is archived or
    /// withdrawn.
    #[must_use]
    pub fn corrected(
        &self,
        winner: CompetitionPlayerId,
        loser: CompetitionPlayerId,
        scores: (Score, Score),
    ) -> Self {
        Self {
            winner,
            loser,
            winner_score: scores.0,
            loser_score: scores.1,
            ..self.clone()
        }
    }

    /// The game, withdrawn.
    #[must_use]
    pub fn withdraw(&self) -> Self {
        Self {
            withdrawn: true,
            ..self.clone()
        }
    }

    /// The game, no longer withdrawn.
    #[must_use]
    pub fn reverse_withdrawal(&self) -> Self {
        Self {
            withdrawn: false,
            ..self.clone()
        }
    }

    /// Whether the player `id` won or lost the game.
    #[must_use]
    pub fn involves(&self, id: &CompetitionPlayerId) -> bool {
        &self.winner == id || &self.loser == id
    }
}
