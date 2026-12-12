//! A player in a competition: one of the tournament's players, given a place in one of its
//! competitions, and what they carry forward into it.

use std::fmt;

use super::CompetitionPlayerId;
use super::value_objects::carry_forward::CarryForward;
use crate::tournaments::orders::{OrderError, check_order};
use crate::tournaments::tournament_player::TournamentPlayerId;

/// Every rule a player in a competition can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionPlayerError {
    /// Its order is not a whole number held exactly.
    OrderNotWhole,
    /// Its order is less than 1.
    OrderTooSmall,
    /// It has withdrawn, and can only have its withdrawal reversed.
    Withdrawn,
    /// It has games in use, so it cannot be removed.
    HasGames,
}

impl CompetitionPlayerError {
    /// The code of the rule broken, named as the old site names it.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::OrderNotWhole => "CompetitionPlayer.OrderNotWhole",
            Self::OrderTooSmall => "CompetitionPlayer.OrderTooSmall",
            Self::Withdrawn => "CompetitionPlayer.Withdrawn",
            Self::HasGames => "CompetitionPlayer.HasGames",
        }
    }
}

impl fmt::Display for CompetitionPlayerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CompetitionPlayerError {}

impl From<OrderError> for CompetitionPlayerError {
    fn from(why: OrderError) -> Self {
        match why {
            OrderError::NotWhole => Self::OrderNotWhole,
            OrderError::TooSmall => Self::OrderTooSmall,
        }
    }
}

/// A player in a competition. Never altered: what changes it gives a new one, and asking for what
/// a player already is gives them back as they are.
#[derive(Debug, Clone, PartialEq)]
pub struct CompetitionPlayer {
    id: CompetitionPlayerId,
    tournament_player: TournamentPlayerId,
    order: i64,
    withdrawn: bool,
    carry_forward: CarryForward,
}

impl CompetitionPlayer {
    /// The new player known by `id`, who is the tournament player `tournament_player` at `order`,
    /// not withdrawn and carrying nothing forward.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.OrderNotWhole` or `CompetitionPlayer.OrderTooSmall`, the first rule the
    /// order breaks.
    pub fn new(
        id: CompetitionPlayerId,
        tournament_player: TournamentPlayerId,
        order: f64,
    ) -> Result<Self, CompetitionPlayerError> {
        Ok(Self {
            id,
            tournament_player,
            order: check_order(order)?,
            withdrawn: false,
            carry_forward: CarryForward::none(),
        })
    }

    /// The player known by `id`, as an event kept them: at `order`, withdrawn or not, carrying
    /// `carry_forward`.
    #[must_use]
    pub fn kept(
        id: CompetitionPlayerId,
        tournament_player: TournamentPlayerId,
        order: i64,
        withdrawn: bool,
        carry_forward: CarryForward,
    ) -> Self {
        Self {
            id,
            tournament_player,
            order,
            withdrawn,
            carry_forward,
        }
    }

    /// Whether this is a bye, which fills a place in a knockout but is nobody.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id.
    #[must_use]
    pub fn is_bye(&self) -> bool {
        self.id == CompetitionPlayerId::bye()
    }

    /// The id the player is known by.
    #[must_use]
    pub fn id(&self) -> &CompetitionPlayerId {
        &self.id
    }

    /// The tournament's player this is.
    #[must_use]
    pub fn tournament_player(&self) -> &TournamentPlayerId {
        &self.tournament_player
    }

    /// Where the player comes when the competition lists them, lowest first.
    #[must_use]
    pub fn order(&self) -> i64 {
        self.order
    }

    /// Whether the player has withdrawn.
    #[must_use]
    pub fn withdrawn(&self) -> bool {
        self.withdrawn
    }

    /// What they bring into the competition from play it did not score.
    #[must_use]
    pub fn carry_forward(&self) -> &CarryForward {
        &self.carry_forward
    }

    /// The player, withdrawn. Withdrawing one who has withdrawn gives them back as they are.
    #[must_use]
    pub fn withdraw(&self) -> Self {
        if self.withdrawn {
            return self.clone();
        }
        Self {
            withdrawn: true,
            ..self.clone()
        }
    }

    /// The player, playing again. Reversing the withdrawal of one who has not withdrawn gives them
    /// back as they are.
    #[must_use]
    pub fn reverse_withdrawal(&self) -> Self {
        Self {
            withdrawn: false,
            ..self.clone()
        }
    }

    /// The player, at `order`, which is the competition's to work out.
    #[must_use]
    pub fn with_order(&self, order: i64) -> Self {
        Self {
            order,
            ..self.clone()
        }
    }

    /// The player, carrying `carry_forward` forward in place of what they carried before.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.Withdrawn` for a withdrawn player, who can only have their withdrawal
    /// reversed.
    pub fn with_carry_forward(
        &self,
        carry_forward: CarryForward,
    ) -> Result<Self, CompetitionPlayerError> {
        self.ensure_playing()?;
        if self.carry_forward == carry_forward {
            return Ok(self.clone());
        }
        Ok(Self {
            carry_forward,
            ..self.clone()
        })
    }

    /// Whether the player can be moved.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.Withdrawn` for a withdrawn player.
    pub fn ensure_movable(&self) -> Result<(), CompetitionPlayerError> {
        self.ensure_playing()
    }

    /// Whether the player can be removed, given whether they have games in use. A withdrawn player
    /// is refused first, since their withdrawal is reversed before anything else is done to them.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.Withdrawn`, then `CompetitionPlayer.HasGames`.
    pub fn ensure_removable(&self, has_games: bool) -> Result<(), CompetitionPlayerError> {
        self.ensure_playing()?;
        if has_games {
            return Err(CompetitionPlayerError::HasGames);
        }
        Ok(())
    }

    /// Whether the player can be removed because their tournament player is archived, given
    /// whether they have games in use. A withdrawn player is removed too, since an archived
    /// tournament player is in no competition, and nobody is there to reverse the withdrawal.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.HasGames` for one with games in use.
    pub fn ensure_removable_as_archived(
        &self,
        has_games: bool,
    ) -> Result<(), CompetitionPlayerError> {
        if has_games {
            return Err(CompetitionPlayerError::HasGames);
        }
        Ok(())
    }

    fn ensure_playing(&self) -> Result<(), CompetitionPlayerError> {
        if self.withdrawn {
            return Err(CompetitionPlayerError::Withdrawn);
        }
        Ok(())
    }
}
