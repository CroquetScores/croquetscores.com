//! Why a tournament refuses what it is asked, or is not rebuilt.

use std::fmt;

use crate::text::SlugError;
use crate::tournaments::team::TeamError;
use crate::tournaments::team_player::TeamPlayerError;
use crate::tournaments::tournament_player::TournamentPlayerError;
use crate::tournaments::value_objects::tournament_address::TournamentAddressCode;
use crate::validation::{Code, ValidationError};

/// Why a tournament will not do what it was asked, or is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TournamentError {
    /// The tournament is archived, and can only be restored.
    Archived,
    /// The website's site does not offer the sport.
    SportNotOffered,
    /// The website's site does not offer the format.
    FormatNotOffered,
    /// It finishes before it starts.
    FinishesBeforeStarts,
    /// It starts in the year after next, or later.
    StartsAfterNextYear,
    /// It finishes in the year after next, or later.
    FinishesAfterNextYear,
    /// The region is not one of the country's.
    RegionNotInCountry,
    /// It is said to be both national and international.
    NationalAndInternational,
    /// A level test is said to be drawn in a tournament that is not played by teams.
    DrawnTestsWithoutTeams,
    /// Whoever asks may not change the tournament.
    NotAManager,
    /// The account to take off is the last manager.
    LastManager,
    /// The account to make a scorer already manages the tournament.
    AlreadyAManager,
    /// Another player has the id.
    PlayerAlreadyAdded,
    /// Another player has the name, archived or not, however it is capitalised.
    PlayerNameTaken,
    /// The tournament has no such player.
    NoSuchPlayer,
    /// A side of a pair was asked of a player whose name is not a pair's.
    NotAPair,
    /// The tournament is played by teams, which play between their own players.
    PlayedByTeams,
    /// It holds what only its format can have, so its format is not changed.
    PlayedByTeamsFixed,
    /// Whoever asks may neither manage the tournament nor change a world ranking name in it.
    NotAManagerOrRankingOfficer,
    /// The sport has no world rankings of its own, so there is no world ranking name to
    /// change.
    NoWorldRankings,
    /// A player's own rules refuse what is asked.
    Player(TournamentPlayerError),
    /// A team's own rules refuse what is asked, or the team is archived.
    Team(TeamError),
    /// A team player's own rules refuse what is asked.
    TeamPlayer(TeamPlayerError),
    /// The tournament has no such team.
    NoSuchTeam,
    /// Another team has the id.
    TeamAlreadyAdded,
    /// Another team has the name, however it is capitalised.
    TeamNameTaken,
    /// Another team has the short name, however it is capitalised.
    TeamShortNameTaken,
    /// The tournament is not played by teams, so it has none.
    NotPlayedByTeams,
    /// The team has no such player.
    NoSuchTeamPlayer,
    /// A player in a team already has the id, in any team.
    TeamPlayerAlreadyAdded,
    /// Another player in the team has the name, however it is capitalised.
    TeamPlayerNameTaken,
    /// The name makes no slug, although the player's own rules let it through: a letter the
    /// slug leaves out entirely. It is refused as a slug is refused.
    Slug(SlugError),
    /// Another competition has the id.
    CompetitionAlreadyAdded,
    /// Another competition has the name, archived or not, however it is capitalised.
    CompetitionNameTaken,
    /// The most hoops is not a whole number of at least 1.
    MaximumHoopsInvalid,
    /// A competition played under handicap does not count towards the world rankings.
    HandicapInWorldRankings,
    /// A competition allowing drawn games does not count towards the world rankings.
    DrawsInWorldRankings,
    /// Only a golf croquet competition can be played as Advantage.
    AdvantageNotGolfCroquet,
    /// A competition played as Advantage is not played with handicaps as well.
    AdvantageWithHandicap,
    /// An Advantage competition does not count towards the world rankings.
    AdvantageInWorldRankings,
    /// The competition has games, so it cannot be switched to or from Advantage.
    AdvantageHasGames,
    /// The tournament has no such competition.
    NoSuchCompetition,
    /// The competition is archived, and can only be restored.
    CompetitionArchived,
    /// The competition is not a block.
    NotABlock,
    /// The competition is not a knockout.
    NotAKnockout,
    /// The competition is not a Swiss.
    NotASwiss,
    /// The competition is a test, which is not made a block, a knockout or a Swiss.
    NotABlockKnockoutOrSwiss,
    /// The competition is already of the kind it was asked to be made, so what was asked is an
    /// update of it and not a change of kind.
    CompetitionAlreadyThatKind,
    /// The competition has a game kept, archived or withdrawn among them, so its kind is fixed.
    CompetitionHasGames,
    /// A losers knockout's players and places come from the knockout it takes losers from, so it
    /// is not made another kind.
    LosersKnockoutKindFixed,
    /// The change to the draw moves a player who has games.
    KnockoutPlayerHasGames,
    /// A round with a decided match cannot be made a shorter best-of.
    KnockoutRoundHasDecidedMatch,
    /// A round cannot be changed once a game has been played in a later one.
    KnockoutLaterRoundHasGames,
    /// The knockout has no such round that sends losers on.
    NoSuchRound,
    /// The players or the competitions in use have no such place.
    NoSuchPlace,
    /// A losers knockout has as many places as the round it takes losers from has matches.
    LosersKnockoutPlacesFixed,
    /// Another knockout takes the losers of this one, which a draw of another size would give
    /// other places.
    KnockoutHasLosersKnockouts,
    /// Another knockout in use takes the losers of this one.
    KnockoutHasLosersKnockoutsInUse,
    /// The knockout this one takes losers from is archived.
    LosersKnockoutSourceArchived,
    /// A test between a team and itself: a team does not play itself.
    TestAgainstItself,
    /// A test finishes on a day before the one it starts on.
    TestFinishesBeforeStarts,
    /// A test starts on a day before the tournament's first.
    TestStartsBeforeTournament,
    /// A test finishes on a day after the tournament's last.
    TestFinishesAfterTournament,
    /// A test with games between its teams' players is given other teams.
    TestHasGames,
    /// A test with a match started is archived.
    TestHasGamesInUse,
    /// More matches have started than the test is expected to have.
    ExpectedMatchesBelowStarted,
    /// Two players have played more games than a match is the best of.
    BestOfBelowGamesPlayed,
    /// The tournament's format has no groups, so a test cannot be in one.
    FormatHasNoGroups,
    /// The competition is not a test.
    NotATest,
    /// Where it would be found is not an address: the year it starts is not one a
    /// tournament can start in.
    Address(ValidationError<TournamentAddressCode>),
    /// A stream that never creates the tournament is not a tournament's. Not a code of its
    /// own.
    NotCreated,
    /// A kept event says something a tournament cannot be made from: a website, a name, a
    /// moment, a format, a sport, a place, an address or an account that is not one. Not a
    /// code of its own: nothing else refuses it.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl TournamentError {
    /// The code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Archived => "Tournament.Archived",
            Self::SportNotOffered => "Tournament.SportNotOffered",
            Self::FormatNotOffered => "Tournament.FormatNotOffered",
            Self::FinishesBeforeStarts => "Tournament.FinishesBeforeStarts",
            Self::StartsAfterNextYear => "Tournament.StartsAfterNextYear",
            Self::FinishesAfterNextYear => "Tournament.FinishesAfterNextYear",
            Self::RegionNotInCountry => "Tournament.RegionNotInCountry",
            Self::NationalAndInternational => "Tournament.NationalAndInternational",
            Self::DrawnTestsWithoutTeams => "Tournament.DrawnTestsWithoutTeams",
            Self::NotAManager => "Tournament.NotAManager",
            Self::LastManager => "Tournament.LastManager",
            Self::AlreadyAManager => "Tournament.AlreadyAManager",
            Self::PlayerAlreadyAdded => "Tournament.PlayerAlreadyAdded",
            Self::PlayerNameTaken => "Tournament.PlayerNameTaken",
            Self::NoSuchPlayer => "Tournament.NoSuchPlayer",
            Self::NotAPair => "Tournament.NotAPair",
            Self::PlayedByTeams => "Tournament.PlayedByTeams",
            Self::PlayedByTeamsFixed => "Tournament.PlayedByTeamsFixed",
            Self::NotAManagerOrRankingOfficer => "Tournament.NotAManagerOrRankingOfficer",
            Self::NoWorldRankings => "Tournament.NoWorldRankings",
            Self::Player(refusal) => refusal.code(),
            Self::Team(refusal) => refusal.code(),
            Self::TeamPlayer(refusal) => refusal.code(),
            Self::NoSuchTeam => "Tournament.NoSuchTeam",
            Self::TeamAlreadyAdded => "Tournament.TeamAlreadyAdded",
            Self::TeamNameTaken => "Tournament.TeamNameTaken",
            Self::TeamShortNameTaken => "Tournament.TeamShortNameTaken",
            Self::NotPlayedByTeams => "Tournament.NotPlayedByTeams",
            Self::NoSuchTeamPlayer => "Team.NoSuchPlayer",
            Self::TeamPlayerAlreadyAdded => "Tournament.TeamPlayerAlreadyAdded",
            Self::TeamPlayerNameTaken => "Team.PlayerNameTaken",
            Self::Slug(refusal) => refusal.code(),
            Self::CompetitionAlreadyAdded => "Tournament.CompetitionAlreadyAdded",
            Self::CompetitionNameTaken => "Tournament.CompetitionNameTaken",
            Self::MaximumHoopsInvalid => "Tournament.MaximumHoopsInvalid",
            Self::HandicapInWorldRankings => "Tournament.HandicapInWorldRankings",
            Self::DrawsInWorldRankings => "Tournament.DrawsInWorldRankings",
            Self::AdvantageNotGolfCroquet => "Tournament.AdvantageNotGolfCroquet",
            Self::AdvantageWithHandicap => "Tournament.AdvantageWithHandicap",
            Self::AdvantageInWorldRankings => "Tournament.AdvantageInWorldRankings",
            Self::AdvantageHasGames => "Tournament.AdvantageHasGames",
            Self::NoSuchCompetition => "Tournament.NoSuchCompetition",
            Self::CompetitionArchived => "Tournament.CompetitionArchived",
            Self::NotABlock => "Tournament.NotABlock",
            Self::NotAKnockout => "Tournament.NotAKnockout",
            Self::NotASwiss => "Tournament.NotASwiss",
            Self::NotABlockKnockoutOrSwiss => "Tournament.NotABlockKnockoutOrSwiss",
            Self::CompetitionAlreadyThatKind => "Tournament.CompetitionAlreadyThatKind",
            Self::CompetitionHasGames => "Tournament.CompetitionHasGames",
            Self::LosersKnockoutKindFixed => "Tournament.LosersKnockoutKindFixed",
            Self::KnockoutPlayerHasGames => "Tournament.KnockoutPlayerHasGames",
            Self::KnockoutRoundHasDecidedMatch => "Tournament.KnockoutRoundHasDecidedMatch",
            Self::KnockoutLaterRoundHasGames => "Tournament.KnockoutLaterRoundHasGames",
            Self::NoSuchRound => "Tournament.NoSuchRound",
            Self::NoSuchPlace => "Tournament.NoSuchPlace",
            Self::LosersKnockoutPlacesFixed => "Tournament.LosersKnockoutPlacesFixed",
            Self::KnockoutHasLosersKnockouts => "Tournament.KnockoutHasLosersKnockouts",
            Self::KnockoutHasLosersKnockoutsInUse => "Tournament.KnockoutHasLosersKnockoutsInUse",
            Self::LosersKnockoutSourceArchived => "Tournament.LosersKnockoutSourceArchived",
            Self::TestAgainstItself => "Tournament.TestAgainstItself",
            Self::TestFinishesBeforeStarts => "Tournament.TestFinishesBeforeStarts",
            Self::TestStartsBeforeTournament => "Tournament.TestStartsBeforeTournament",
            Self::TestFinishesAfterTournament => "Tournament.TestFinishesAfterTournament",
            Self::TestHasGames => "Tournament.TestHasGames",
            Self::TestHasGamesInUse => "Tournament.TestHasGamesInUse",
            Self::ExpectedMatchesBelowStarted => "Tournament.ExpectedMatchesBelowStarted",
            Self::BestOfBelowGamesPlayed => "Tournament.BestOfBelowGamesPlayed",
            Self::FormatHasNoGroups => "Tournament.FormatHasNoGroups",
            Self::NotATest => "Tournament.NotATest",
            Self::Address(refusal) => refusal.code().as_str(),
            Self::NotCreated => "Tournament.NotCreated",
            Self::Unreadable { .. } => "Tournament.Unreadable",
        }
    }
}

impl fmt::Display for TournamentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TournamentError {}
