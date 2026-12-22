//! What kind of competition one is, as its tournament holds it: a block, a knockout, a Swiss or a
//! test, with what each is played by.

use super::CompetitionPlayerId;
use crate::tournaments::team::TeamId;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;

/// What kind of competition it is, as the tournament tells it: whatever asks says it, since the
/// tournament keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionType {
    /// A block, where players who meet play each other and are ranked by what they win, each match
    /// the best of `best_of` games, and two players who meet in as many matches as there are
    /// `rounds` are not met again.
    Block {
        /// How many games a match is the best of.
        best_of: u64,
        /// How many matches two players can have in the block.
        rounds: u64,
    },
    /// A Swiss.
    Swiss,
    /// A knockout, drawn as it says, and, where `losers` is set, taking its players as the losers of
    /// the rounds of another knockout.
    Knockout {
        /// Its draw.
        draw: KnockoutDraw,
        /// Whether its players are the losers of another knockout's rounds.
        losers: bool,
    },
    /// A test, between two teams, whose games are between a player of each. Its players are its
    /// teams' and are not entered in it, so they are told of here, with the team each plays for.
    Test {
        /// The first of its two teams.
        first_team: TeamId,
        /// The second of its two teams.
        second_team: TeamId,
        /// How many games a match of the test is the best of.
        best_of: u64,
        /// How many matches the test is expected to have, which it may not start more of.
        expected_matches: u64,
        /// Its teams' players.
        players: Vec<TestPlayer>,
    },
}

/// A player of one of a test's teams, as the tournament tells the test they are. A game in the test is
/// between two of them, known in it by the id given here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestPlayer {
    /// The id the player is known by in the test's games.
    pub id: CompetitionPlayerId,
    /// The team the player plays for.
    pub team: TeamId,
    /// Whether the player is archived, and so out of the way.
    pub archived: bool,
}

impl CompetitionType {
    /// Whether it is a test, whose players the competition is told of, not keeps.
    #[must_use]
    pub fn is_test(&self) -> bool {
        matches!(self, Self::Test { .. })
    }

    /// The two kinds whose standings a withdrawn player's games are taken out of.
    #[must_use]
    pub fn is_block_or_swiss(&self) -> bool {
        matches!(self, Self::Block { .. } | Self::Swiss)
    }

    /// The kind whose withdrawn players' games still count, since its matches are played out from them.
    #[must_use]
    pub fn is_knockout(&self) -> bool {
        matches!(self, Self::Knockout { .. })
    }

    pub(super) fn draw(&self) -> Option<&KnockoutDraw> {
        match self {
            Self::Knockout { draw, .. } => Some(draw),
            _ => None,
        }
    }

    pub(super) fn is_losers(&self) -> bool {
        matches!(self, Self::Knockout { losers: true, .. })
    }
}
