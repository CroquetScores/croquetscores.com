//! Why a competition refuses what it is asked, or is not rebuilt.

use super::CompetitionPlayerError;
use std::fmt;

/// Why a competition refuses what it is asked, or cannot be made from what was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionError {
    /// A player's own rule was broken.
    Player(CompetitionPlayerError),
    /// The tournament player is already in the competition.
    PlayerAlreadyEntered,
    /// The competition has no such player, or no such bye.
    NoSuchPlayer,
    /// The competition has no such game.
    NoSuchGame,
    /// A knockout has no standings for a carry forward to count in.
    NoStandings,
    /// Only a block's or a Swiss's games are withdrawn.
    NotABlockOrSwiss,
    /// The game is archived, and cannot be withdrawn.
    GameArchived,
    /// The match the game would be part of is already decided.
    MatchDecided,
    /// The winner made fewer points than the loser, or as many without a mark where drawn games are
    /// not allowed.
    WinnerNotAhead,
    /// The loser's score is marked as the winner's, which a game does not say.
    LoserMarked,
    /// The two players of a test's game play for the same team, and a game is between two teams.
    SameTeam,
    /// The test has started as many matches as it is expected to have, and the two players have not met.
    ExpectedMatchesReached,
    /// A test's player who is archived is out of the way, and plays no game.
    TeamPlayerArchived,
    /// A correction would make a won game drawn, or a drawn game won.
    ResultChanged,
    /// Only a test's games are moved, since a block's, a knockout's and a Swiss's are played in an order
    /// that decides them.
    NotATest,
    /// The winner and the loser are the same player, who cannot play themselves.
    SamePlayer,
    /// A bye is entered somewhere other than a knockout.
    ByeOutsideKnockout,
    /// The knockout's draw has a game in use, so its players and byes cannot change.
    DrawFixed,
    /// Every place in the knockout's draw is filled.
    DrawFull,
    /// The knockout's draw is not yet filled with players and byes, so no game can be played in it.
    DrawNotFilled,
    /// The two players are not drawn to play each other in the knockout.
    NotDrawnToMeet,
    /// The players of a losers knockout are the losers of the round it takes them from.
    PlayersSetAutomatically,
    /// The draw, or the competition's order, has no such place.
    NoSuchPlace,
    /// Only a losers knockout takes its players from another knockout.
    NotALosersKnockout,
    /// The winner of the game's match has played on in a later round, or the change would leave a
    /// game counted by nobody.
    WinnerHasPlayedOn,
    /// A carry forward breaks a rule, named as the carry forward names it.
    CarryForward(&'static str),
    /// A score is not one a game can have, named as the score names it.
    Score(&'static str),
    /// A kept event says something a competition cannot be made from.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl CompetitionError {
    /// The code of the refusal. Every code is written into the program, so that one can be held
    /// after the refusal is gone, as a rule broken is.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Player(refusal) => refusal.code(),
            Self::PlayerAlreadyEntered => "Competition.PlayerAlreadyEntered",
            Self::NoSuchPlayer => "Competition.NoSuchPlayer",
            Self::NoSuchGame => "Competition.NoSuchGame",
            Self::NoStandings => "Competition.NoStandings",
            Self::NotABlockOrSwiss => "Competition.NotABlockOrSwiss",
            Self::GameArchived => "Game.Archived",
            Self::MatchDecided => "Competition.MatchDecided",
            Self::WinnerNotAhead => "Game.WinnerNotAhead",
            Self::LoserMarked => "Game.LoserMarked",
            Self::SameTeam => "Competition.SameTeam",
            Self::ExpectedMatchesReached => "Competition.ExpectedMatchesReached",
            Self::TeamPlayerArchived => "TeamPlayer.Archived",
            Self::ResultChanged => "Game.ResultChanged",
            Self::NotATest => "Competition.NotATest",
            Self::SamePlayer => "Game.SamePlayer",
            Self::ByeOutsideKnockout => "Competition.ByeOutsideKnockout",
            Self::DrawFixed => "Competition.DrawFixed",
            Self::DrawFull => "Competition.DrawFull",
            Self::DrawNotFilled => "Competition.DrawNotFilled",
            Self::NotDrawnToMeet => "Competition.NotDrawnToMeet",
            Self::PlayersSetAutomatically => "Competition.PlayersSetAutomatically",
            Self::NoSuchPlace => "Competition.NoSuchPlace",
            Self::NotALosersKnockout => "Competition.NotALosersKnockout",
            Self::WinnerHasPlayedOn => "Competition.WinnerHasPlayedOn",
            Self::CarryForward(code) | Self::Score(code) => code,
            Self::Unreadable { .. } => "Competition.Unreadable",
        }
    }
}

impl fmt::Display for CompetitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CompetitionError {}

impl From<CompetitionPlayerError> for CompetitionError {
    fn from(refusal: CompetitionPlayerError) -> Self {
        Self::Player(refusal)
    }
}
