//! A tournament: created on a website, and run by its managers.
//!
//! Everything it is, it says was caused by whoever asked for it, since organising a
//! tournament is many people's work. Whoever creates it is its first manager, and only a
//! manager can change it afterwards, so every operation that changes it is told who asks and
//! asks that before anything else. Its scorers enter scores, which nothing records yet, and
//! can do nothing else. Writing commentary is not a change of that kind: any account may
//! (`allow_writing_commentary`).
//!
//! What it is given is refused as each value would be on its own before it gets here; what
//! the tournament refuses is what it asks of them together, and of them against what it
//! already holds.

mod competition_in_tournament;
mod competition_reference;
mod id;

pub use competition_in_tournament::{
    CompetitionInTournament, CompetitionRules, CompetitionRulesSaid, CompetitionShape,
    KnockoutRoundsPlayed, LosersOf, TestDetails, TestPlayed,
};
pub use competition_reference::{
    CompetitionReference, CompetitionReferenceCode, CompetitionReferenceDetails,
    CompetitionReferenceError,
};
pub use id::{TournamentId, TournamentKind};

use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::accounts::account::AccountId;
use crate::accounts::asker::Asker;
use crate::common::aggregate_root::{AggregateRoot, State};
use crate::common::orders::{Direction, ORDER_STEP, order_after, order_past};
use crate::common::read_only_date::ReadOnlyDate;
use crate::common::slug::{Slug, SlugError};
use crate::common::trim::trim;
use crate::common::unicode::case::lowercase;
use crate::common::validation::{Code, ValidationError};
use crate::common::website::Website;
use crate::events::{
    BlockAdded, BlockUpdated, CompetitionArchived, CompetitionMoved, CompetitionRestored,
    CompetitionsSpacedOut, Event, KnockoutAdded, KnockoutUpdated, ManagerAdded, ManagerRemoved,
    Maybe, Number, ScorerAdded, ScorerRemoved, SwissAdded, SwissUpdated, TeamAdded, TeamArchived,
    TeamMoved, TeamPlayerAdded, TeamPlayerArchived, TeamPlayerMoved, TeamPlayerRestored,
    TeamPlayerUpdated, TeamPlayersSpacedOut, TeamRestored, TeamUpdated, TeamsSpacedOut, TestAdded,
    TestUpdated, TournamentArchived, TournamentCreated, TournamentPlayerAdded,
    TournamentPlayerArchived, TournamentPlayerMoved, TournamentPlayerRestored,
    TournamentPlayerUpdated, TournamentPlayersSpacedOut, TournamentRestored, TournamentUpdated,
};
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::free_slugs::{first_free, slugs_for};
use crate::tournaments::team::TeamId;
use crate::tournaments::team::{Team, TeamDetails, TeamError};
use crate::tournaments::team_player::TeamPlayerId;
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerError};
use crate::tournaments::tournament_player::TournamentPlayerId;
use crate::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerError,
};
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::countries::Countries;
use crate::tournaments::value_objects::country::Country;
use crate::tournaments::value_objects::expected_matches::ExpectedMatches;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::region::Region;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::sports::sports_offered;
use crate::tournaments::value_objects::test_group::TestGroup;
use crate::tournaments::value_objects::tie_break::TieBreak;
use crate::tournaments::value_objects::tournament_address::{
    TournamentAddress, TournamentAddressCode,
};
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_formats::formats_offered;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;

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
    /// slug leaves out entirely. The old site refuses it as a slug is refused, so does this.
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
    /// The change to the draw moves a player who has games.
    KnockoutPlayerHasGames,
    /// A round with a decided match cannot be made a shorter best-of.
    KnockoutRoundHasDecidedMatch,
    /// A round cannot be changed once a game has been played in a later one.
    KnockoutLaterRoundHasGames,
    /// The knockout has no such round that sends losers on.
    NoSuchRound,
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
    /// A stream that never creates the tournament is not a tournament's. The old site finds
    /// this out when something asks the tournament what it is, and throws. Not a code of the
    /// old site's.
    NotCreated,
    /// A kept event says something a tournament cannot be made from: a website, a name, a
    /// moment, a format, a sport, a place, an address or an account that is not one. Not a
    /// code of the old site's, which throws a type error.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl TournamentError {
    /// The code of the refusal, which is the old site's where it has one.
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
            Self::KnockoutPlayerHasGames => "Tournament.KnockoutPlayerHasGames",
            Self::KnockoutRoundHasDecidedMatch => "Tournament.KnockoutRoundHasDecidedMatch",
            Self::KnockoutLaterRoundHasGames => "Tournament.KnockoutLaterRoundHasGames",
            Self::NoSuchRound => "Tournament.NoSuchRound",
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

/// What creating a tournament says, and updating it says again. Its region, if it has one, is
/// given by its code and found among its country's, so that a region of another country is the
/// tournament's to refuse. National, international and whether a level test is drawn may each
/// be left unsaid, and what a tournament is when they are is its own to decide.
#[derive(Debug, Clone)]
pub struct TournamentDetails<'a> {
    /// What it is called.
    pub name: &'a TournamentName,
    /// When it starts.
    pub starts: ReadOnlyDate,
    /// When it finishes.
    pub finishes: ReadOnlyDate,
    /// How it is played.
    pub format: TournamentFormat,
    /// What it is played at.
    pub sport: Sport,
    /// The country it is played in.
    pub country: &'a Country,
    /// The code of the region of that country it is played in, if any.
    pub region: Option<&'a str>,
    /// What is said beneath its name, if anything.
    pub subtitle: Option<&'a TournamentSubtitle>,
    /// Whether a test level on matches is drawn, where that is said.
    pub level_tests_drawn: Option<bool>,
    /// Whether it is a national event, where that is said.
    pub national: Option<bool>,
    /// Whether it is an international event, where that is said.
    pub international: Option<bool>,
}

// Everything a tournament is apart from who runs it, as the last creating or updating left it.
#[derive(Debug, Clone)]
struct Settled {
    website: Website,
    name: TournamentName,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    format: TournamentFormat,
    sport: Sport,
    country: Country,
    region: Option<Region>,
    subtitle: Option<TournamentSubtitle>,
    // As it was kept, which is nothing for a tournament kept before it was said: the old site
    // then records an update of what has not changed, since it never wrote the field.
    level_tests_drawn: Option<bool>,
    national: bool,
    international: bool,
    address: TournamentAddress,
}

// What a tournament is, as an event writes it, so that two writings are the same when every
// field is, and an update that changes nothing records nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Written {
    name: String,
    starts: String,
    finishes: String,
    format: String,
    sport: String,
    country: String,
    region: Option<String>,
    subtitle: Option<String>,
    level_tests_drawn: Option<bool>,
    national: bool,
    international: bool,
    address: String,
}

impl Settled {
    fn written(&self) -> Written {
        Written {
            name: self.name.to_string(),
            starts: self.starts.to_iso_string(),
            finishes: self.finishes.to_iso_string(),
            format: self.format.name().to_owned(),
            sport: self.sport.code().to_owned(),
            country: self.country.code().to_owned(),
            region: self.region.as_ref().map(|region| region.code().to_owned()),
            subtitle: self
                .subtitle
                .as_ref()
                .map(|subtitle| subtitle.markdown().to_owned()),
            level_tests_drawn: self.level_tests_drawn,
            national: self.national,
            international: self.international,
            address: self.address.to_string(),
        }
    }
}

/// What a tournament is, as what has happened to it leaves it.
#[derive(Debug, Default)]
pub struct TournamentState {
    settled: Option<Settled>,
    // By the order the players were first added in, which is how players of the same order
    // are told apart. How they are listed is `Tournament::players`.
    players: Vec<TournamentPlayer>,
    // By the order the competitions were first added in, as the players are. How they are
    // listed is `Tournament::competitions`.
    competitions: Vec<CompetitionInTournament>,
    // By the order the teams were first added in, as the players are. How they are listed is
    // `Tournament::teams`.
    teams: Vec<Team>,
    // Every address it has been found at, the first first, each once.
    addresses: Vec<TournamentAddress>,
    archived: bool,
    // In the order they were made.
    managers: Vec<AccountId>,
    scorers: Vec<AccountId>,
}

fn unreadable(what: &str, why: impl fmt::Display) -> TournamentError {
    TournamentError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn moment(written: &str) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_iso_string(written).map_err(|why| unreadable("the moment", why.code()))
}

fn account(written: &str) -> Result<AccountId, TournamentError> {
    AccountId::read(written).map_err(|why| unreadable("the account", why.code()))
}

impl TournamentState {
    // What an event of creating or updating says, made into what a tournament is, all of it
    // read before any of it changes the tournament.
    fn settle_from(&self, website: Website, written: &Written) -> Result<Settled, TournamentError> {
        let country = Countries::there_are()
            .find(&written.country)
            .ok_or_else(|| unreadable("the country", &written.country))?;
        let region = match &written.region {
            None => None,
            Some(code) => Some(
                country
                    .find_region(code)
                    .ok_or_else(|| unreadable("the region", code))?
                    .clone(),
            ),
        };
        let address = TournamentAddress::read(&written.address)
            .map_err(|why| unreadable("the address", why.code()))?;
        Ok(Settled {
            website,
            name: TournamentName::from(&written.name).map_err(|why| unreadable("the name", why))?,
            starts: moment(&written.starts)?,
            finishes: moment(&written.finishes)?,
            format: TournamentFormat::from(&written.format)
                .map_err(|why| unreadable("the format", why))?,
            sport: Sport::from(&written.sport).map_err(|why| unreadable("the sport", why))?,
            country: country.clone(),
            region,
            subtitle: match &written.subtitle {
                None => None,
                Some(text) => {
                    TournamentSubtitle::from(text).map_err(|why| unreadable("the subtitle", why))?
                }
            },
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address,
        })
    }

    // The player an event names by the words it has them in, which is how the old site finds
    // them, so that a name that is no id's is a player there is not.
    fn player_written(&self, written: &str) -> Option<&TournamentPlayer> {
        self.players
            .iter()
            .find(|player| player.id().value() == written)
    }

    fn player_becomes(&mut self, player: TournamentPlayer) {
        if let Some(had) = self.players.iter_mut().find(|had| had.id() == player.id()) {
            *had = player;
        }
    }

    // The competition an event names by the words it has it in, which is how the old site finds
    // it.
    fn competition_written(&self, written: &str) -> Option<&CompetitionInTournament> {
        self.competitions
            .iter()
            .find(|competition| competition.reference.id().value() == written)
    }

    // The reference an event of adding a competition makes.
    fn reference_of(
        &self,
        id: &str,
        name: &str,
        slug: &str,
        order: &Number,
    ) -> Result<CompetitionReference, TournamentError> {
        let id = competition_id(id)?;
        CompetitionReference::from(
            id,
            &CompetitionReferenceDetails {
                name,
                slug,
                order: written_number(order),
                archived: None,
            },
        )
        .map_err(|why| unreadable("the competition", why.code()))
    }

    // How a competition is played and counted as an event says it. An event kept before a
    // maximum was said has none written, and is then the usual for its sport, which is what
    // every competition had been played to; one kept before Advantage could be said is of a
    // competition that was not.
    fn rules_of(
        &self,
        (handicap, draws_allowed, world_rankings): (bool, bool, bool),
        maximum_hoops: &Maybe<Number>,
        advantage: Option<bool>,
    ) -> Result<CompetitionRules, TournamentError> {
        let sport = self
            .settled
            .as_ref()
            .ok_or(TournamentError::NotCreated)?
            .sport;
        Ok(CompetitionRules {
            handicap,
            draws_allowed,
            world_rankings,
            maximum_hoops: match maximum_hoops {
                Maybe::Absent => Some(f64::from(sport.usual_maximum_hoops())),
                Maybe::Null => None,
                Maybe::Value(number) => Some(written_number(number)),
            },
            advantage: advantage.unwrap_or(false),
        })
    }

    fn competition_added(&mut self, competition: CompetitionInTournament) {
        // Adding under an id the tournament has replaces that competition where it stands, as
        // the old site's map does, rather than adding another.
        match self
            .competitions
            .iter_mut()
            .find(|had| had.reference.id() == competition.reference.id())
        {
            Some(had) => *had = competition,
            None => self.competitions.push(competition),
        }
    }

    // An update of a competition the tournament has: its name is read again as a reference's
    // is, and its shape and rules are what the update says. One it does not have is passed
    // over.
    fn competition_updated(
        &mut self,
        written: &str,
        name: &str,
        shape: CompetitionShape,
        rules: CompetitionRules,
    ) -> Result<(), TournamentError> {
        if let Some(found) = self.competition_written(written) {
            let reference = reference_with(&found.reference, Some(name), None, None)?;
            let id = reference.id().clone();
            if let Some(had) = self
                .competitions
                .iter_mut()
                .find(|had| *had.reference.id() == id)
            {
                *had = CompetitionInTournament {
                    reference,
                    shape,
                    rules,
                };
            }
        }
        Ok(())
    }

    fn competition_has(&mut self, reference: CompetitionReference) {
        if let Some(had) = self
            .competitions
            .iter_mut()
            .find(|had| had.reference.id() == reference.id())
        {
            had.reference = reference;
        }
    }

    fn team_written(&self, written: &str) -> Option<&Team> {
        self.teams.iter().find(|team| team.id().value() == written)
    }

    fn team_becomes(&mut self, team: Team) {
        if let Some(had) = self.teams.iter_mut().find(|had| had.id() == team.id()) {
            *had = team;
        }
    }

    // The player `player` of the team `team`, changed by `becoming` where both are there. Where
    // the team or the player is not, nothing is read or changed, as the old site has it.
    fn team_player_becomes(
        &mut self,
        team: &str,
        player: &str,
        becoming: impl FnOnce(&TeamPlayer) -> Result<TeamPlayer, TournamentError>,
    ) -> Result<(), TournamentError> {
        let Some(had_team) = self.team_written(team) else {
            return Ok(());
        };
        let Some(had_player) = had_team.player_written(player) else {
            return Ok(());
        };
        let changed = becoming(had_player)?;
        let team = had_team.with_player(changed);
        self.team_becomes(team);
        Ok(())
    }

    // Made from the teams rather than kept, so that a team's rename reaches its tests, as the old
    // site names them.
    fn test_name(&self, first: &str, second: &str) -> Result<CompetitionName, TournamentError> {
        let (Some(first), Some(second)) = (self.team_written(first), self.team_written(second))
        else {
            return Err(TournamentError::NoSuchTeam);
        };
        CompetitionName::from(&format!("{} v {}", first.short_name(), second.short_name()))
            .map_err(|why| unreadable("the test's name", why.code().as_str()))
    }

    // A team given another short name gives every test it is in another name with it, and keeps
    // each test's slug, as a competition renamed does. An archived test is left as it is: the
    // number archiving gave it is what keeps its old name free, and renaming it would take that
    // back.
    fn rename_tests_of(&mut self, written: &str) -> Result<(), TournamentError> {
        let mut renamed = Vec::new();
        for competition in &self.competitions {
            if let CompetitionShape::Test {
                first_team,
                second_team,
                ..
            } = &competition.shape
                && !competition.reference.archived()
                && (first_team.value() == written || second_team.value() == written)
            {
                let name = self
                    .test_name(first_team.value(), second_team.value())
                    .map_err(|why| unreadable("the test", why.code()))?;
                renamed.push((competition.reference.id().clone(), name));
            }
        }
        for (id, name) in renamed {
            if let Some(had) = self
                .competitions
                .iter_mut()
                .find(|had| *had.reference.id() == id)
            {
                let reference = reference_with(&had.reference, Some(name.as_str()), None, None)?;
                had.reference = reference;
            }
        }
        Ok(())
    }

    fn become_settled(&mut self, settled: Settled) {
        if !self.addresses.contains(&settled.address) {
            self.addresses.push(settled.address.clone());
        }
        self.settled = Some(settled);
    }
}

impl State for TournamentState {
    type Event = Event;
    type Kind = TournamentKind;
    type Error = TournamentError;

    fn apply(&mut self, event: &Event) -> Result<(), TournamentError> {
        // Read all of what an event says before any of it changes the tournament, so that an
        // event that cannot be applied leaves it as it was.
        match event {
            Event::TournamentCreated(created) => {
                let website = Website::from(&created.website)
                    .map_err(|why| unreadable("the website", why.code()))?;
                let settled = self.settle_from(website, &written_by(created))?;
                moment(&created.occurred_at)?;
                // Whoever created it is its first manager, and says so by having caused its
                // creation.
                let creator = account(&created.created_by)?;
                self.become_settled(settled);
                add_once(&mut self.managers, creator);
            }
            Event::TournamentUpdated(updated) => {
                let website = self
                    .settled
                    .as_ref()
                    .ok_or(TournamentError::NotCreated)?
                    .website;
                let settled = self.settle_from(website, &written_by_update(updated))?;
                moment(&updated.occurred_at)?;
                self.become_settled(settled);
            }
            Event::TournamentArchived(archived) => {
                moment(&archived.occurred_at)?;
                self.archived = true;
            }
            Event::TournamentRestored(restored) => {
                moment(&restored.occurred_at)?;
                self.archived = false;
            }
            Event::ManagerAdded(added) => {
                let manager = account(&added.account)?;
                moment(&added.occurred_at)?;
                self.scorers.retain(|scorer| *scorer != manager);
                add_once(&mut self.managers, manager);
            }
            Event::ManagerRemoved(removed) => {
                moment(&removed.occurred_at)?;
                // Named by the words the event has it in, and an account that is not one is
                // taken off nothing, as on the old site.
                self.managers
                    .retain(|manager| manager.value() != removed.account);
            }
            Event::ScorerAdded(added) => {
                let scorer = account(&added.account)?;
                moment(&added.occurred_at)?;
                add_once(&mut self.scorers, scorer);
            }
            Event::ScorerRemoved(removed) => {
                moment(&removed.occurred_at)?;
                self.scorers
                    .retain(|scorer| scorer.value() != removed.account);
            }
            Event::TournamentPlayerAdded(added) => {
                let id = TournamentPlayerId::read(&added.player_id)
                    .map_err(|why| unreadable("the player", why.code()))?;
                let slug =
                    Slug::read(&added.slug).map_err(|why| unreadable("the slug", why.code()))?;
                let player = TournamentPlayer::from(
                    id,
                    &TournamentPlayerDetails {
                        name: &added.name,
                        representing: added.representing.as_deref(),
                        handicap: added.handicap.as_deref(),
                        flag: added.flag.as_deref(),
                        world_ranking_name: added.world_ranking_name.as_deref(),
                    },
                    slug,
                    written_number(&added.order),
                )
                .map_err(|why| unreadable("the player", why.code()))?;
                moment(&added.occurred_at)?;
                // Adding under an id the tournament has replaces that player where they stand,
                // as the old site's map does, rather than adding another.
                match self.players.iter_mut().find(|had| had.id() == player.id()) {
                    Some(had) => *had = player,
                    None => self.players.push(player),
                }
            }
            Event::TournamentPlayerUpdated(updated) => {
                moment(&updated.occurred_at)?;
                // What is kept of a player the tournament does not have is passed over unread,
                // as the old site does.
                if let Some(had) = self.player_written(&updated.player_id) {
                    let player = had
                        .update(&TournamentPlayerDetails {
                            name: &updated.name,
                            representing: updated.representing.as_deref(),
                            handicap: updated.handicap.as_deref(),
                            flag: updated.flag.as_deref(),
                            world_ranking_name: updated.world_ranking_name.as_deref(),
                        })
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(had) = self.player_written(&archived.player_id) {
                    // Whether the player had games was asked when it was recorded, and a player
                    // who had any was never archived.
                    let player = had
                        .archive(false)
                        .and_then(|player| player.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerRestored(restored) => {
                moment(&restored.occurred_at)?;
                if let Some(had) = self.player_written(&restored.player_id) {
                    let player = had.restore();
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerMoved(moved) => {
                moment(&moved.occurred_at)?;
                if let Some(had) = self.player_written(&moved.player_id) {
                    let player = had
                        .with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    if let Some(had) = self.player_written(written) {
                        #[allow(clippy::cast_precision_loss)]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let player = had
                            .with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))?;
                        self.player_becomes(player);
                    }
                }
            }
            Event::BlockAdded(added) => {
                let reference = self.reference_of(
                    &added.competition_id,
                    &added.name,
                    &added.slug,
                    &added.order,
                )?;
                let shape = CompetitionShape::Block {
                    best_of: best_of_of(&added.best_of)?,
                    rounds: Rounds::from(written_number(&added.rounds))
                        .map_err(|why| unreadable("the rounds", why))?,
                    tie_break: TieBreak::from(&added.tie_break)
                        .map_err(|why| unreadable("the tie break", why))?,
                };
                let rules = self.rules_of(
                    (added.handicap, added.draws_allowed, added.world_rankings),
                    &added.maximum_hoops,
                    added.advantage,
                )?;
                moment(&added.occurred_at)?;
                self.competition_added(CompetitionInTournament {
                    reference,
                    shape,
                    rules,
                });
            }
            Event::KnockoutAdded(added) => {
                let reference = self.reference_of(
                    &added.competition_id,
                    &added.name,
                    &added.slug,
                    &added.order,
                )?;
                let shape = CompetitionShape::Knockout {
                    draw: draw_of(&added.places, &added.rounds)?,
                    losers_of: match (&added.losers_of_competition_id, &added.losers_of_round) {
                        (Some(source), Some(round)) => Some(LosersOf {
                            competition_id: competition_id(source)?,
                            round: written_number(round),
                        }),
                        _ => None,
                    },
                };
                let rules = self.rules_of(
                    (added.handicap, added.draws_allowed, added.world_rankings),
                    &added.maximum_hoops,
                    added.advantage,
                )?;
                moment(&added.occurred_at)?;
                self.competition_added(CompetitionInTournament {
                    reference,
                    shape,
                    rules,
                });
            }
            Event::SwissAdded(added) => {
                let reference = self.reference_of(
                    &added.competition_id,
                    &added.name,
                    &added.slug,
                    &added.order,
                )?;
                let shape = CompetitionShape::Swiss {
                    best_of: best_of_of(&added.best_of)?,
                };
                let rules = self.rules_of(
                    (added.handicap, added.draws_allowed, added.world_rankings),
                    &added.maximum_hoops,
                    added.advantage,
                )?;
                moment(&added.occurred_at)?;
                self.competition_added(CompetitionInTournament {
                    reference,
                    shape,
                    rules,
                });
            }
            // What an update says of a competition's shape and rules is read whether or not the
            // tournament has the competition, as the old site does; only its name is passed over
            // with the rest of an update of one it does not have.
            Event::BlockUpdated(updated) => {
                let shape = CompetitionShape::Block {
                    best_of: best_of_of(&updated.best_of)?,
                    rounds: Rounds::from(written_number(&updated.rounds))
                        .map_err(|why| unreadable("the rounds", why))?,
                    tie_break: TieBreak::from(&updated.tie_break)
                        .map_err(|why| unreadable("the tie break", why))?,
                };
                let rules = self.rules_of(
                    (
                        updated.handicap,
                        updated.draws_allowed,
                        updated.world_rankings,
                    ),
                    &updated.maximum_hoops,
                    updated.advantage,
                )?;
                moment(&updated.occurred_at)?;
                self.competition_updated(&updated.competition_id, &updated.name, shape, rules)?;
            }
            Event::KnockoutUpdated(updated) => {
                let draw = draw_of(&updated.places, &updated.rounds)?;
                let rules = self.rules_of(
                    (
                        updated.handicap,
                        updated.draws_allowed,
                        updated.world_rankings,
                    ),
                    &updated.maximum_hoops,
                    updated.advantage,
                )?;
                moment(&updated.occurred_at)?;
                // Updating keeps whose losers it takes.
                let losers_of = match self.competition_written(&updated.competition_id) {
                    Some(CompetitionInTournament {
                        shape: CompetitionShape::Knockout { losers_of, .. },
                        ..
                    }) => losers_of.clone(),
                    _ => None,
                };
                self.competition_updated(
                    &updated.competition_id,
                    &updated.name,
                    CompetitionShape::Knockout { draw, losers_of },
                    rules,
                )?;
            }
            Event::SwissUpdated(updated) => {
                let shape = CompetitionShape::Swiss {
                    best_of: best_of_of(&updated.best_of)?,
                };
                let rules = self.rules_of(
                    (
                        updated.handicap,
                        updated.draws_allowed,
                        updated.world_rankings,
                    ),
                    &updated.maximum_hoops,
                    updated.advantage,
                )?;
                moment(&updated.occurred_at)?;
                self.competition_updated(&updated.competition_id, &updated.name, shape, rules)?;
            }
            Event::TestAdded(added) => {
                let name = self
                    .test_name(&added.first_team_id, &added.second_team_id)
                    .map_err(|why| unreadable("the test", why.code()))?;
                let shape = test_shape_of(
                    &added.first_team_id,
                    &added.second_team_id,
                    &added.starts,
                    &added.finishes,
                    &added.expected_matches,
                    &added.best_of,
                    added.group.as_deref(),
                )?;
                let reference = self.reference_of(
                    &added.competition_id,
                    name.as_str(),
                    &added.slug,
                    &added.order,
                )?;
                let rules = self.rules_of(
                    (added.handicap, added.draws_allowed, added.world_rankings),
                    &added.maximum_hoops,
                    added.advantage,
                )?;
                moment(&added.occurred_at)?;
                self.competition_added(CompetitionInTournament {
                    reference,
                    shape,
                    rules,
                });
            }
            Event::TestUpdated(updated) => {
                let name = self
                    .test_name(&updated.first_team_id, &updated.second_team_id)
                    .map_err(|why| unreadable("the test", why.code()))?;
                let shape = test_shape_of(
                    &updated.first_team_id,
                    &updated.second_team_id,
                    &updated.starts,
                    &updated.finishes,
                    &updated.expected_matches,
                    &updated.best_of,
                    updated.group.as_deref(),
                )?;
                let rules = self.rules_of(
                    (
                        updated.handicap,
                        updated.draws_allowed,
                        updated.world_rankings,
                    ),
                    &updated.maximum_hoops,
                    updated.advantage,
                )?;
                moment(&updated.occurred_at)?;
                // The slug and the order stay the test's, so that its address still finds it.
                self.competition_updated(&updated.competition_id, name.as_str(), shape, rules)?;
            }
            Event::CompetitionArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(found) = self.competition_written(&archived.competition_id) {
                    // Each change is made as the old site makes it, one at a time, and each
                    // asks the reference to be what a reference is.
                    let reference = reference_with(&found.reference, None, Some(true), None)?;
                    let reference =
                        reference_with(&reference, archived.name.as_deref(), None, None)?;
                    let reference = reference_with(
                        &reference,
                        None,
                        None,
                        Some(written_number(&archived.order)),
                    )?;
                    self.competition_has(reference);
                }
            }
            Event::CompetitionRestored(restored) => {
                moment(&restored.occurred_at)?;
                if let Some(found) = self.competition_written(&restored.competition_id) {
                    let reference = reference_with(&found.reference, None, Some(false), None)?;
                    self.competition_has(reference);
                }
            }
            Event::CompetitionMoved(moved) => {
                moment(&moved.occurred_at)?;
                if let Some(found) = self.competition_written(&moved.competition_id) {
                    let reference = reference_with(
                        &found.reference,
                        None,
                        None,
                        Some(written_number(&moved.order)),
                    )?;
                    self.competition_has(reference);
                }
            }
            Event::CompetitionsSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.competition_ids.iter().enumerate() {
                    if let Some(found) = self.competition_written(written) {
                        #[allow(clippy::cast_precision_loss)]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let reference = reference_with(&found.reference, None, None, Some(order))?;
                        self.competition_has(reference);
                    }
                }
            }
            Event::TeamAdded(added) => {
                let id = TeamId::read(&added.team_id)
                    .map_err(|why| unreadable("the team", why.code()))?;
                let slug =
                    Slug::read(&added.slug).map_err(|why| unreadable("the slug", why.code()))?;
                let team = Team::from(
                    id,
                    &TeamDetails {
                        name: &added.name,
                        short_name: &added.short_name,
                        flag: added.flag.as_deref(),
                    },
                    slug,
                    written_number(&added.order),
                )
                .map_err(|why| unreadable("the team", why.code()))?;
                moment(&added.occurred_at)?;
                // Adding under an id the tournament has replaces that team where it stands, as the
                // old site's map does.
                match self.teams.iter_mut().find(|had| had.id() == team.id()) {
                    Some(had) => *had = team,
                    None => self.teams.push(team),
                }
            }
            Event::TeamUpdated(updated) => {
                moment(&updated.occurred_at)?;
                if let Some(had) = self.team_written(&updated.team_id) {
                    let team = had
                        .update(&TeamDetails {
                            name: &updated.name,
                            short_name: &updated.short_name,
                            flag: updated.flag.as_deref(),
                        })
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
                self.rename_tests_of(&updated.team_id)?;
            }
            Event::TeamArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(had) = self.team_written(&archived.team_id) {
                    // Whether the team played in a test was asked when it was recorded, and a team
                    // that did was never archived.
                    let team = had
                        .archive(false)
                        .and_then(|team| team.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
            }
            Event::TeamRestored(restored) => {
                moment(&restored.occurred_at)?;
                if let Some(had) = self.team_written(&restored.team_id) {
                    let team = had.restore();
                    self.team_becomes(team);
                }
            }
            Event::TeamMoved(moved) => {
                moment(&moved.occurred_at)?;
                if let Some(had) = self.team_written(&moved.team_id) {
                    let team = had
                        .with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
            }
            Event::TeamsSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.team_ids.iter().enumerate() {
                    if let Some(had) = self.team_written(written) {
                        #[allow(clippy::cast_precision_loss)]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let team = had
                            .with_order(order)
                            .map_err(|why| unreadable("the team", why.code()))?;
                        self.team_becomes(team);
                    }
                }
            }
            // What is kept of a player of a team the tournament does not have is passed over
            // without being read, as the old site passes it over: only a team that is there is
            // asked what its player is.
            Event::TeamPlayerAdded(added) => {
                moment(&added.occurred_at)?;
                if let Some(had) = self.team_written(&added.team_id) {
                    let id = TeamPlayerId::read(&added.player_id)
                        .map_err(|why| unreadable("the player", why.code()))?;
                    let slug = Slug::read(&added.slug)
                        .map_err(|why| unreadable("the slug", why.code()))?;
                    let player = TeamPlayer::from(
                        id,
                        &TeamPlayerDetails {
                            name: &added.name,
                            world_ranking_name: added.world_ranking_name.as_deref(),
                        },
                        slug,
                        written_number(&added.order),
                    )
                    .map_err(|why| unreadable("the player", why.code()))?;
                    let team = had.with_player(player);
                    self.team_becomes(team);
                }
            }
            Event::TeamPlayerUpdated(updated) => {
                moment(&updated.occurred_at)?;
                self.team_player_becomes(&updated.team_id, &updated.player_id, |had| {
                    had.update(&TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                    })
                    .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerArchived(archived) => {
                moment(&archived.occurred_at)?;
                self.team_player_becomes(&archived.team_id, &archived.player_id, |had| {
                    had.archive(false)
                        .and_then(|player| player.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerRestored(restored) => {
                moment(&restored.occurred_at)?;
                self.team_player_becomes(&restored.team_id, &restored.player_id, |had| {
                    Ok(had.restore())
                })?;
            }
            Event::TeamPlayerMoved(moved) => {
                moment(&moved.occurred_at)?;
                self.team_player_becomes(&moved.team_id, &moved.player_id, |had| {
                    had.with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    #[allow(clippy::cast_precision_loss)]
                    let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                    self.team_player_becomes(&spaced.team_id, written, |had| {
                        had.with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))
                    })?;
                }
            }
            // What a tournament holds besides, and what is done to it, comes with the teams;
            // the old site passes over any other kind of event without a word.
            _ => {}
        }
        Ok(())
    }
}

fn competition_id(written: &str) -> Result<CompetitionId, TournamentError> {
    CompetitionId::read(written).map_err(|why| unreadable("the competition", why.code()))
}

fn best_of_of(written: &Number) -> Result<BestOf, TournamentError> {
    BestOf::from(written_number(written)).map_err(|why| unreadable("the best of", why))
}

fn draw_of(places: &Number, rounds: &[Number]) -> Result<KnockoutDraw, TournamentError> {
    let rounds: Vec<f64> = rounds.iter().map(written_number).collect();
    KnockoutDraw::from(written_number(places), &rounds)
        .map_err(|why| unreadable("the draw", why.code()))
}

// A reference as it was, with what it says changed: made again, as the old site makes it, so
// that it is asked what a reference is asked.
fn reference_with(
    reference: &CompetitionReference,
    name: Option<&str>,
    archived: Option<bool>,
    order: Option<f64>,
) -> Result<CompetitionReference, TournamentError> {
    #[allow(clippy::cast_precision_loss)]
    let was = reference.order() as f64;
    CompetitionReference::from(
        reference.id().clone(),
        &CompetitionReferenceDetails {
            name: name.unwrap_or_else(|| reference.name().as_str()),
            slug: reference.slug().as_str(),
            order: order.unwrap_or(was),
            archived: Some(archived.unwrap_or_else(|| reference.archived())),
        },
    )
    .map_err(|why| unreadable("the competition", why.code()))
}

// What kind of competition is asked for, for what is updated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Block,
    Knockout,
    Swiss,
    Test,
}

impl Kind {
    fn of(shape: &CompetitionShape) -> Self {
        match shape {
            CompetitionShape::Block { .. } => Self::Block,
            CompetitionShape::Knockout { .. } => Self::Knockout,
            CompetitionShape::Swiss { .. } => Self::Swiss,
            CompetitionShape::Test { .. } => Self::Test,
        }
    }

    fn not_a(self) -> TournamentError {
        match self {
            Self::Block => TournamentError::NotABlock,
            Self::Knockout => TournamentError::NotAKnockout,
            Self::Swiss => TournamentError::NotASwiss,
            Self::Test => TournamentError::NotATest,
        }
    }
}

fn test_shape_of(
    first_team: &str,
    second_team: &str,
    starts: &str,
    finishes: &str,
    expected_matches: &Number,
    best_of: &Number,
    group: Option<&str>,
) -> Result<CompetitionShape, TournamentError> {
    Ok(CompetitionShape::Test {
        first_team: TeamId::read(first_team).map_err(|why| unreadable("the team", why.code()))?,
        second_team: TeamId::read(second_team).map_err(|why| unreadable("the team", why.code()))?,
        starts: day_written(starts)?,
        finishes: day_written(finishes)?,
        expected_matches: ExpectedMatches::from(written_number(expected_matches))
            .map_err(|why| unreadable("the expected matches", why))?,
        best_of: best_of_of(best_of)?,
        group: match group {
            Some(written) => {
                TestGroup::from(written).map_err(|why| unreadable("the test's group", why))?
            }
            None => None,
        },
    })
}

// Whole days are held as midnight in UTC, the only form a moment is read in, so that two days
// compare as the days they are.
fn day_written(written: &str) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_iso_string(&format!("{written}T00:00:00.000Z"))
        .map_err(|why| unreadable("the day", why.code()))
}

// The day as the string an event keeps it as. A moment is always written in UTC, so the day is
// the UTC one, and the strings compare in day order.
fn day_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// A number of hoops as an event writes it: a whole number as one, as the old site's language
// writes it, and nothing as nothing.
fn maximum_hoops_written(most: Option<f64>) -> Maybe<Number> {
    #[allow(clippy::cast_possible_truncation)]
    match most {
        None => Maybe::Null,
        Some(most) if most.fract() == 0.0 && most.abs() < 9.0e15 => {
            Maybe::Value(Number::from(most as i64))
        }
        Some(most) => Number::from_f64(most).map_or(Maybe::Null, Maybe::Value),
    }
}

// A number as it was kept, which the old site reads as the number it is.
fn written_number(number: &Number) -> f64 {
    number.as_f64().unwrap_or(f64::NAN)
}

// A name is the same name however it is capitalised and however its accents were typed, as a
// reader takes it.
fn same_name(one: &str, other: &str) -> bool {
    lowercase(one).nfc().eq(lowercase(other).nfc())
}

// Whatever a player is added with or updated to, they have a world ranking name, since it is
// what the public site knows a player by from one tournament to the next: the one given, or
// their name where none was, in every sport.
fn known_in_the_rankings<'a>(details: &TournamentPlayerDetails<'a>) -> TournamentPlayerDetails<'a> {
    let blank = trim(details.world_ranking_name.unwrap_or("")).is_empty();
    TournamentPlayerDetails {
        world_ranking_name: if blank {
            Some(details.name)
        } else {
            details.world_ranking_name
        },
        ..*details
    }
}

// A team player's world ranking name, as `known_in_the_rankings` gives a tournament's player's.
fn known_in_the_rankings_of_team<'a>(details: &TeamPlayerDetails<'a>) -> TeamPlayerDetails<'a> {
    let blank = trim(details.world_ranking_name.unwrap_or("")).is_empty();
    TeamPlayerDetails {
        world_ranking_name: if blank {
            Some(details.name)
        } else {
            details.world_ranking_name
        },
        ..*details
    }
}

// What a player is, as an event of them writes it, so that two players are the same when
// every one of these is, and an update that changes nothing records nothing.
fn same_player(one: &TournamentPlayer, other: &TournamentPlayer) -> bool {
    one.name() == other.name()
        && one.representing() == other.representing()
        && one.handicap() == other.handicap()
        && one.flag().map(ToString::to_string) == other.flag().map(ToString::to_string)
        && one.world_ranking_name() == other.world_ranking_name()
}

fn add_once(accounts: &mut Vec<AccountId>, account: AccountId) {
    if !accounts.contains(&account) {
        accounts.push(account);
    }
}

fn written_by(created: &TournamentCreated) -> Written {
    Written {
        name: created.name.clone(),
        starts: created.starts.clone(),
        finishes: created.finishes.clone(),
        format: created.format.clone(),
        sport: created.sport.clone(),
        country: created.country.clone(),
        region: created.region.clone(),
        subtitle: created.subtitle.clone(),
        level_tests_drawn: created.level_tests_drawn,
        national: created.national,
        international: created.international,
        address: created.address.clone(),
    }
}

fn written_by_update(updated: &TournamentUpdated) -> Written {
    Written {
        name: updated.name.clone(),
        starts: updated.starts.clone(),
        finishes: updated.finishes.clone(),
        format: updated.format.clone(),
        sport: updated.sport.clone(),
        country: updated.country.clone(),
        region: updated.region.clone(),
        subtitle: updated.subtitle.clone(),
        level_tests_drawn: updated.level_tests_drawn,
        national: updated.national,
        international: updated.international,
        address: updated.address.clone(),
    }
}

// Whether a test level on matches is drawn: as it is said, or where nothing is said, as the
// format has always had it. Only a tournament played by teams has tests to draw.
fn level_tests_drawn_for(
    format: TournamentFormat,
    said: Option<bool>,
) -> Result<bool, TournamentError> {
    if said == Some(true) && !format.is_team_format() {
        return Err(TournamentError::DrawnTestsWithoutTeams);
    }
    Ok(said.unwrap_or_else(|| format.draws_level_tests()))
}

// The moment the year begins, in milliseconds since the start of 1970. The old site's
// `Date.UTC(year, 0, 1)` reads a year from 0 to 99 as one of the twentieth century, which is
// not reproduced: the year it is asked of is the year of a clock, and no clock says one.
fn start_of_year(year: i64) -> i64 {
    // Days from the civil calendar's own count, the first of January being the first day of a
    // year in which March is the first month, shifted back.
    let shifted = year - 1;
    let era = shifted.div_euclid(400);
    let year_of_era = shifted.rem_euclid(400);
    let day_of_year = 306;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    (era * 146_097 + day_of_era - 719_468) * 86_400_000
}

// What `details` make of a tournament on `website`, asked for at `at`, refused on the first
// thing asked of them together that they do not hold to, and found where `address_in` says for
// the year and the sport it is in. One `brought_over` from the old sites keeps the finish they
// gave it.
fn settle(
    website: Website,
    details: &TournamentDetails<'_>,
    at: ReadOnlyDate,
    brought_over: bool,
    address_in: impl FnOnce(i64, Sport) -> Result<TournamentAddress, TournamentError>,
) -> Result<Settled, TournamentError> {
    let TournamentDetails {
        starts,
        finishes,
        format,
        sport,
        country,
        ..
    } = *details;
    if !sports_offered(website.site()).contains(&sport) {
        return Err(TournamentError::SportNotOffered);
    }
    if !formats_offered(website.site()).contains(&format) {
        return Err(TournamentError::FormatNotOffered);
    }
    if finishes.to_millis() < starts.to_millis() {
        return Err(TournamentError::FinishesBeforeStarts);
    }
    // Counted in UTC, as the year of the tournament's address is, so that the year a
    // tournament may be found at is the year it may start in.
    let year_after_next = start_of_year(at.utc_year() + 2);
    if starts.to_millis() >= year_after_next {
        return Err(TournamentError::StartsAfterNextYear);
    }
    // Asked after its start, so that one wholly too far ahead is refused for its start, where
    // the year was most likely typed wrongly.
    if !brought_over && finishes.to_millis() >= year_after_next {
        return Err(TournamentError::FinishesAfterNextYear);
    }
    let region = match details.region {
        None => None,
        Some(code) => Some(
            country
                .find_region(code)
                .ok_or(TournamentError::RegionNotInCountry)?
                .clone(),
        ),
    };
    let national = details.national.unwrap_or(false);
    let international = details.international.unwrap_or(false);
    if national && international {
        return Err(TournamentError::NationalAndInternational);
    }
    let level_tests_drawn = level_tests_drawn_for(format, details.level_tests_drawn)?;
    Ok(Settled {
        website,
        name: details.name.clone(),
        starts,
        finishes,
        format,
        sport,
        country: country.clone(),
        region,
        subtitle: details.subtitle.cloned(),
        level_tests_drawn: Some(level_tests_drawn),
        national,
        international,
        address: address_in(TournamentAddress::year_of(starts), sport)?,
    })
}

// The address of a tournament named `name` starting in `year` and played at `sport`: the one it
// is found at already where that is of the same year and sport, or else the first of the slugs
// its name makes that `taken` does not say is somebody else's.
fn address_for(
    id: &TournamentId,
    current: Option<&TournamentAddress>,
    name: &TournamentName,
    year: i64,
    sport: Sport,
    taken: &dyn Fn(&TournamentAddress) -> bool,
) -> Result<TournamentAddress, TournamentError> {
    #[allow(clippy::cast_precision_loss)]
    let year = year as f64;
    if let Some(current) = current
        && f64::from(current.year()) == year
        && current.sport() == sport
    {
        return Ok(current.clone());
    }
    let slug = Slug::from_name(name.as_str()).expect("a name is one a slug can be made of");
    let mut last = None;
    for candidate in slugs_for(&slug, id) {
        let address =
            TournamentAddress::from(year, sport, candidate).map_err(TournamentError::Address)?;
        if !taken(&address) {
            return Ok(address);
        }
        last = Some(address);
    }
    // The last slug has the tournament id's own characters, which nobody else can have, so it
    // is the tournament's whatever `taken` says of it.
    Ok(last.expect("the slugs a thing may be found at end with its own characters"))
}

fn creation(settled: &Settled, by: &Asker, at: ReadOnlyDate) -> TournamentCreated {
    let written = settled.written();
    TournamentCreated {
        created_by: by.account().to_string(),
        occurred_at: at.to_iso_string(),
        website: settled.website.host().to_owned(),
        name: written.name,
        starts: written.starts,
        finishes: written.finishes,
        format: written.format,
        sport: written.sport,
        country: written.country,
        region: written.region,
        subtitle: written.subtitle,
        level_tests_drawn: written.level_tests_drawn,
        national: written.national,
        international: written.international,
        address: written.address,
    }
}

/// A tournament.
pub type Tournament = AggregateRoot<TournamentState>;

impl Tournament {
    /// A new tournament `id` on `website`, as `details` say, found at the first address of its
    /// year, its sport and its name that `taken` does not say is somebody else's. Whether an
    /// address is taken is not the tournament's to know, since it does not know what other
    /// tournaments there are.
    ///
    /// # Errors
    ///
    /// The first thing asked of `details` together that they do not hold to.
    ///
    /// # Panics
    ///
    /// Never in practice: a name is one a slug can be made of, and what is recorded is what a
    /// tournament can apply.
    pub fn create(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        let settled = settle(website, details, at, false, |year, sport| {
            address_for(&id, None, details.name, year, sport, taken)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// A tournament brought over from the old sites, as `create` would make it but found at the
    /// year it starts, its sport and `slug`, the slug the old site gave it, so that links to it
    /// still find it. Nothing is asked of whether the address is taken: the old sites never
    /// gave one twice, and the site has no tournament of its own when they are brought over.
    ///
    /// # Errors
    ///
    /// As `create`, but for how far ahead it finishes.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn bring_over(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        slug: &Slug,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        #[allow(clippy::cast_precision_loss)]
        let settled = settle(website, details, at, true, |year, sport| {
            TournamentAddress::from(year as f64, sport, slug.clone())
                .map_err(TournamentError::Address)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// The tournament `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Tournament.Unreadable` where an event says something a tournament cannot be made from,
    /// and `Tournament.NotCreated` where the stream never creates it. A stream like either is
    /// refused whole, and not made into half of a tournament. Where it creates it after something
    /// else, or creates it twice, it is read as the old site reads it, each event as it comes.
    pub fn from_stream(id: TournamentId, events: &[Event]) -> Result<Self, TournamentError> {
        let tournament = Self::rebuilt_from(id, TournamentState::default(), events)?;
        if tournament.state().settled.is_none() {
            return Err(TournamentError::NotCreated);
        }
        Ok(tournament)
    }

    // Every tournament's stream begins by creating it, which `create`, `bring_over` and
    // `from_stream` see to, so what it was created with is always there.
    const CREATED: &'static str = "a tournament's stream begins by creating it";

    fn now(&self) -> &Settled {
        self.state().settled.as_ref().expect(Self::CREATED)
    }

    /// The website it is run on.
    ///
    /// # Panics
    ///
    /// Never: a tournament is made by creating it, or rebuilt from a stream that did.
    #[must_use]
    pub fn website(&self) -> Website {
        self.now().website
    }

    /// What it is called.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn name(&self) -> &TournamentName {
        &self.now().name
    }

    /// When it starts.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn starts(&self) -> ReadOnlyDate {
        self.now().starts
    }

    /// When it finishes.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn finishes(&self) -> ReadOnlyDate {
        self.now().finishes
    }

    /// How it is played.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn format(&self) -> TournamentFormat {
        self.now().format
    }

    /// What it is played at.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn sport(&self) -> Sport {
        self.now().sport
    }

    /// The country it is played in.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn country(&self) -> &Country {
        &self.now().country
    }

    /// The region of its country it is played in, or nothing when it is in none.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn region(&self) -> Option<&Region> {
        self.now().region.as_ref()
    }

    /// What is said beneath its name, if anything.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn subtitle(&self) -> Option<&TournamentSubtitle> {
        self.now().subtitle.as_ref()
    }

    /// Whether a test level on matches is drawn, rather than decided by net games and then net
    /// hoops. Only a tournament played by teams draws one.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn level_tests_drawn(&self) -> bool {
        self.now().level_tests_drawn.unwrap_or(false)
    }

    /// Whether it is a national event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn national(&self) -> bool {
        self.now().national
    }

    /// Whether it is an international event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn international(&self) -> bool {
        self.now().international
    }

    /// Where it is found now.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn address(&self) -> &TournamentAddress {
        &self.now().address
    }

    /// Every address it has been found at, the first first, so that an old link can be sent on
    /// to where it is now.
    #[must_use]
    pub fn addresses(&self) -> &[TournamentAddress] {
        &self.state().addresses
    }

    /// Whether it is set aside.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.state().archived
    }

    /// Its managers, in the order they were made, the one who created it first.
    #[must_use]
    pub fn managers(&self) -> &[AccountId] {
        &self.state().managers
    }

    /// Its scorers, in the order they were made.
    #[must_use]
    pub fn scorers(&self) -> &[AccountId] {
        &self.state().scorers
    }

    /// Whether `account` is one of its managers.
    #[must_use]
    pub fn manages(&self, account: &AccountId) -> bool {
        self.state().managers.contains(account)
    }

    /// Whether `account` is one of its scorers.
    #[must_use]
    pub fn scores(&self, account: &AccountId) -> bool {
        self.state().scorers.contains(account)
    }

    /// Whether `by` may do what a manager may: one of its managers, or an account asking as an
    /// administrator, which may do it to every tournament. Kept apart from `manages`, which
    /// says who the managers are: an administrator let through is not one, so is never counted
    /// among them, nor as the manager a tournament must keep.
    #[must_use]
    pub fn may_manage(&self, by: &Asker) -> bool {
        self.manages(by.account()) || by.is_administrator()
    }

    /// That `account` is a manager of the tournament. A scorer made one is no longer a scorer,
    /// since a manager can do everything a scorer can. Making a manager of a manager records
    /// nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    pub fn add_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Ok(());
        }
        self.record(Event::ManagerAdded(ManagerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer manages the tournament. A tournament always has a manager,
    /// since nobody else can change it, so the last is refused. Taking off an account that does
    /// not manage records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.LastManager` for the last.
    pub fn remove_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.manages(account) {
            return Ok(());
        }
        if self.managers().len() == 1 {
            return Err(TournamentError::LastManager);
        }
        self.record(Event::ManagerRemoved(ManagerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` is a scorer of the tournament. A manager is refused: they can already do
    /// everything a scorer can, and one who wants to do less is taken off the managers first.
    /// Making a scorer of a scorer records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.AlreadyAManager` for a manager.
    pub fn add_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Err(TournamentError::AlreadyAManager);
        }
        if self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerAdded(ScorerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer scores the tournament. Taking off an account that does not
    /// score records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`.
    pub fn remove_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerRemoved(ScorerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That the tournament is now as `details` say. It keeps its address unless the year it
    /// starts or its sport changes, and is then found at the first address of the new year or
    /// sport that `taken` does not say is somebody else's, which is to say the tournament's own
    /// earlier addresses are not somebody else's: whatever answers `taken` does not count them,
    /// as the old site's does not. An update that changes nothing records nothing.
    ///
    /// Once the tournament holds players, competitions or teams, an update that changes whether
    /// it is played by teams is refused (`Tournament.PlayedByTeamsFixed`); that comes with them.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, and the first thing asked of `details` together that they do not hold to.
    pub fn update(
        &mut self,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let current = self.now();
        let settled = settle(current.website, details, at, false, |year, sport| {
            address_for(
                self.id(),
                Some(&current.address),
                details.name,
                year,
                sport,
                taken,
            )
        })?;
        // What a tournament holds depends on whether it is played by teams, so once it holds
        // anything, a change to that would leave it holding what it could no longer have. A format
        // played by teams is not changed for another once it holds a team either, since a test in
        // one may be in a group the other has none of, and each team format is as it is held.
        let changes_between_teams_and_not =
            settled.format.is_team_format() != current.format.is_team_format();
        let changes_team_format =
            current.format.is_team_format() && settled.format != current.format;
        if (changes_between_teams_and_not || changes_team_format) && self.holds_anything() {
            return Err(TournamentError::PlayedByTeamsFixed);
        }
        let written = settled.written();
        if written == current.written() {
            return Ok(());
        }
        self.record(Event::TournamentUpdated(TournamentUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            name: written.name,
            starts: written.starts,
            finishes: written.finishes,
            format: written.format,
            sport: written.sport,
            country: written.country,
            region: written.region,
            subtitle: written.subtitle,
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address: written.address,
        }));
        Ok(())
    }

    /// Its players, lowest order first, the archived after all the others whatever their order.
    #[must_use]
    pub fn players(&self) -> Vec<&TournamentPlayer> {
        let in_order = self.players_by_order();
        in_order
            .iter()
            .copied()
            .filter(|player| !player.archived())
            .chain(in_order.iter().copied().filter(|player| player.archived()))
            .collect()
    }

    // Every player lowest order first, archived or not: the order that room to move into and
    // spacing out are reckoned in, since an archived player's order still counts, wherever they
    // are listed. Players of the same order are in the order they were first added.
    fn players_by_order(&self) -> Vec<&TournamentPlayer> {
        let mut players: Vec<&TournamentPlayer> = self.state().players.iter().collect();
        players.sort_by_key(|player| player.order());
        players
    }

    // A step more than the highest order there is, for a player put last: one added, or one
    // archived. Archived players still count, so that no order is ever given twice.
    fn next_player_order(&self) -> i64 {
        order_after(self.state().players.iter().map(TournamentPlayer::order))
    }

    // Whether it holds anything whose having depends on its format, archived or not. Its
    // players and its competitions are counted so far: its teams are added to this as they are
    // held.
    fn holds_anything(&self) -> bool {
        !self.state().players.is_empty()
            || !self.state().competitions.is_empty()
            || !self.state().teams.is_empty()
    }

    fn player_found(&self, id: &TournamentPlayerId) -> Result<&TournamentPlayer, TournamentError> {
        self.state()
            .players
            .iter()
            .find(|player| player.id() == id)
            .ok_or(TournamentError::NoSuchPlayer)
    }

    // Another player's name, archived or not, however it is capitalised. An archived player
    // keeps theirs, since the two could not be told apart if they were restored.
    fn refuse_a_player_name_taken(&self, player: &TournamentPlayer) -> Result<(), TournamentError> {
        let name = player.name().to_string();
        if self
            .state()
            .players
            .iter()
            .any(|other| other != player && same_name(&other.name().to_string(), &name))
        {
            return Err(TournamentError::PlayerNameTaken);
        }
        Ok(())
    }

    // A tournament played by teams is played between its teams' players, so it has no players
    // of its own, nor blocks, knockouts or Swiss.
    fn refuse_once_played_by_teams(&self) -> Result<(), TournamentError> {
        if self.format().is_team_format() {
            Err(TournamentError::PlayedByTeams)
        } else {
            Ok(())
        }
    }

    /// That a player was added, as `details` say, given a step more than the highest order
    /// there is, and found at the first slug of their name that no other player has, archived
    /// or not.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.PlayedByTeams` where it is played by teams, whatever a player
    /// refuses of `details`, `Tournament.PlayerAlreadyAdded` where another player has the id
    /// and `Tournament.PlayerNameTaken` where another has the name.
    ///
    /// # Panics
    ///
    /// Never in practice: a name that passes is one a slug can be made of.
    pub fn add_player(
        &mut self,
        id: TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.refuse_once_played_by_teams()?;
        let details = known_in_the_rankings(details);
        // Asked what a player is first, so that a name that is no name is refused as one
        // rather than as a slug that cannot be made of it.
        TournamentPlayer::ensure_valid(&details).map_err(TournamentError::Player)?;
        let slug = Slug::from_name(details.name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .players
            .iter()
            .map(|player| player.slug().to_string())
            .collect();
        let slug = first_free(&slug, &id, &taken);
        #[allow(clippy::cast_precision_loss)]
        let player = TournamentPlayer::from(id, &details, slug, self.next_player_order() as f64)
            .map_err(TournamentError::Player)?;
        if self.player_found(player.id()).is_ok() {
            return Err(TournamentError::PlayerAlreadyAdded);
        }
        self.refuse_a_player_name_taken(&player)?;
        self.record(Event::TournamentPlayerAdded(TournamentPlayerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            representing: player.representing().map(str::to_owned),
            handicap: player.handicap().map(str::to_owned),
            flag: player.flag().map(ToString::to_string),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            slug: player.slug().to_string(),
            order: Number::from(player.order()),
        }));
        Ok(())
    }

    fn player_updated(player: &TournamentPlayer, by: &Asker, at: ReadOnlyDate) -> Event {
        Event::TournamentPlayerUpdated(TournamentPlayerUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            representing: player.representing().map(str::to_owned),
            handicap: player.handicap().map(str::to_owned),
            flag: player.flag().map(ToString::to_string),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
        })
    }

    /// That the player `id` is now as `details` say. An update that changes nothing records
    /// nothing. A player updated to no world ranking name is known by their name as it is then,
    /// not by the name they had (updatePlayer.feature).
    ///
    /// # Errors
    ///
    /// As `add_player` for who asks and whether it is archived, `Tournament.NoSuchPlayer` where
    /// there is no such player, whatever the player refuses, and `Tournament.PlayerNameTaken`
    /// where another has the name.
    pub fn update_player(
        &mut self,
        id: &TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.player_found(id)?;
        let player = found
            .update(&known_in_the_rankings(details))
            .map_err(TournamentError::Player)?;
        self.refuse_a_player_name_taken(&player)?;
        if same_player(&player, found) {
            return Ok(());
        }
        self.record(Self::player_updated(&player, by, at));
        Ok(())
    }

    /// That the player `id` is set aside. Whether they have played any games is not the
    /// tournament's to know, so whatever asks says, and the player refuses if they have. They
    /// are out of the way, so they are put last, given a step more than the highest order there
    /// is, and keep that order if they are restored. Archiving one who is archived records
    /// nothing.
    ///
    /// # Errors
    ///
    /// As `update_player`, and `TournamentPlayer.HasGames` for a player who has played games.
    pub fn archive_player(
        &mut self,
        id: &TournamentPlayerId,
        has_played_games: bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.player_found(id)?;
        if found.archived() {
            return Ok(());
        }
        found
            .archive(has_played_games)
            .map_err(TournamentError::Player)?;
        self.record(Event::TournamentPlayerArchived(TournamentPlayerArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(self.next_player_order()),
        }));
        Ok(())
    }

    /// That the player `id` is moved a place among those not archived: given the order halfway
    /// between the two they now come between, rounded down, with every player spaced out again
    /// first where there is no whole number left in the room. An archived player keeps their
    /// order and still counts. Moving the first up or the last down records nothing, since
    /// there is nowhere for them to go.
    ///
    /// # Errors
    ///
    /// As `update_player`, and `TournamentPlayer.Archived` for an archived player.
    ///
    /// # Panics
    ///
    /// Never in practice: once the players are spaced out there is room to move into.
    pub fn move_player(
        &mut self,
        id: &TournamentPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.player_found(id)?
            .ensure_movable()
            .map_err(TournamentError::Player)?;
        let in_use: Vec<&TournamentPlayer> = self
            .players_by_order()
            .into_iter()
            .filter(|player| !player.archived())
            .collect();
        let place = in_use
            .iter()
            .position(|player| player.id() == id)
            .expect("a player there is, not archived, is in use");
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))
        .map(|player| player.id().clone());
        let Some(passed) = passed else {
            return Ok(());
        };
        let order_past_passed = |tournament: &Self| {
            let all = tournament.players_by_order();
            let orders: Vec<i64> = all.iter().map(|player| player.order()).collect();
            let at = all
                .iter()
                .position(|player| *player.id() == passed)
                .expect("the player passed is one of the players");
            order_past(&orders, at, direction)
        };
        let mut order = order_past_passed(self);
        if order.is_none() {
            let player_ids = self
                .players_by_order()
                .iter()
                .map(|player| player.id().to_string())
                .collect();
            self.record(Event::TournamentPlayersSpacedOut(
                TournamentPlayersSpacedOut {
                    created_by: by.account().to_string(),
                    occurred_at: at.to_iso_string(),
                    player_ids,
                },
            ));
            order = order_past_passed(self);
        }
        let order = order.expect("spaced out, there is room to move into");
        self.record(Event::TournamentPlayerMoved(TournamentPlayerMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the archived player `id` is restored. One who is not records nothing.
    ///
    /// # Errors
    ///
    /// As `update_player` for who asks, whether it is archived and whether there is such a
    /// player.
    pub fn restore_player(
        &mut self,
        id: &TournamentPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.player_found(id)?.archived() {
            return Ok(());
        }
        self.record(Event::TournamentPlayerRestored(TournamentPlayerRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    /// Whether `by` may change its players' world ranking names: whoever may manage it, or an
    /// account asking as a world ranking officer, which may do that to every tournament of a
    /// sport ranked across the world that it holds the role for, and nothing else. In any other
    /// sport there are no rankings for it to look after, and in one it holds no role for they
    /// are not its to.
    #[must_use]
    pub fn may_change_world_ranking_names(&self, by: &Asker) -> bool {
        self.may_manage(by)
            || (self.sport().has_world_rankings() && by.looks_after(self.sport().code()))
    }

    /// That the player `id`'s world ranking name is now `world_ranking_name`, their name where
    /// it is blank, and nothing else about them changed. Recorded as the player being updated.
    /// Changing it to what it is records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManagerOrRankingOfficer` unless `by` may change world ranking names,
    /// `Tournament.Archived` once it is archived, `Tournament.NoWorldRankings` where the sport
    /// has none, `Tournament.NoSuchPlayer`, and whatever the player refuses.
    pub fn change_world_ranking_name(
        &mut self,
        id: &TournamentPlayerId,
        world_ranking_name: &str,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        if !self.may_change_world_ranking_names(by) {
            return Err(TournamentError::NotAManagerOrRankingOfficer);
        }
        self.refuse_once_archived()?;
        // A sport with no world rankings of its own has no world ranking name to change: one
        // given when a player is added or updated is kept, but there is no officer to say
        // another is better.
        if !self.sport().has_world_rankings() {
            return Err(TournamentError::NoWorldRankings);
        }
        let found = self.player_found(id)?;
        let name = found.name().to_string();
        let flag = found.flag().map(ToString::to_string);
        let player = found
            .update(&known_in_the_rankings(&TournamentPlayerDetails {
                name: &name,
                representing: found.representing(),
                handicap: found.handicap(),
                flag: flag.as_deref(),
                world_ranking_name: Some(world_ranking_name),
            }))
            .map_err(TournamentError::Player)?;
        if same_player(&player, found) {
            return Ok(());
        }
        self.record(Self::player_updated(&player, by, at));
        Ok(())
    }

    /// Its competitions, lowest order first, the archived after all the others whatever their
    /// order.
    #[must_use]
    pub fn competitions(&self) -> Vec<&CompetitionInTournament> {
        let in_order = self.competitions_by_order();
        in_order
            .iter()
            .copied()
            .filter(|competition| !competition.reference.archived())
            .chain(
                in_order
                    .iter()
                    .copied()
                    .filter(|competition| competition.reference.archived()),
            )
            .collect()
    }

    // Every competition lowest order first, archived or not, as the players are
    // (`players_by_order`).
    fn competitions_by_order(&self) -> Vec<&CompetitionInTournament> {
        let mut competitions: Vec<&CompetitionInTournament> =
            self.state().competitions.iter().collect();
        competitions.sort_by_key(|competition| competition.reference.order());
        competitions
    }

    // A step more than the highest order there is, for a competition put last: one added, or one
    // archived. Archived competitions still count, so that no order is ever given twice.
    fn next_competition_order(&self) -> i64 {
        order_after(
            self.state()
                .competitions
                .iter()
                .map(|competition| competition.reference.order()),
        )
    }

    fn competition_found(
        &self,
        id: &CompetitionId,
    ) -> Result<&CompetitionInTournament, TournamentError> {
        self.state()
            .competitions
            .iter()
            .find(|competition| competition.reference.id() == id)
            .ok_or(TournamentError::NoSuchCompetition)
    }

    fn refuse_a_competition_name_taken(
        &self,
        id: &CompetitionId,
        name: &CompetitionName,
    ) -> Result<(), TournamentError> {
        if self.state().competitions.iter().any(|other| {
            other.reference.id() != id && same_name(other.reference.name().as_str(), name.as_str())
        }) {
            return Err(TournamentError::CompetitionNameTaken);
        }
        Ok(())
    }

    // The slug and the order a new competition called `name` is given, once it is known that it
    // may be added: the tournament is not archived, and no other competition has its id or its
    // name.
    fn place_for(
        &self,
        id: &CompetitionId,
        name: &CompetitionName,
    ) -> Result<(Slug, i64), TournamentError> {
        self.refuse_once_archived()?;
        self.refuse_once_played_by_teams()?;
        if self
            .state()
            .competitions
            .iter()
            .any(|competition| competition.reference.id() == id)
        {
            return Err(TournamentError::CompetitionAlreadyAdded);
        }
        self.refuse_a_competition_name_taken(id, name)?;
        // The first slug the name makes that no other competition has, archived or not.
        let slug = Slug::from_name(name.as_str()).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .competitions
            .iter()
            .map(|competition| competition.reference.slug().to_string())
            .collect();
        Ok((first_free(&slug, id, &taken), self.next_competition_order()))
    }

    // What a competition's rules are when it is added and `said` is what was said of them. Only a
    // competition in a sport with world rankings, not played under handicap and not allowing
    // drawn games, counts towards them, and does unless it is said not to. Saying one counts
    // when it cannot is refused rather than quietly undone, since whoever said so meant
    // something the competition cannot be.
    fn rules_for(
        &self,
        said: Option<&CompetitionRulesSaid>,
    ) -> Result<CompetitionRules, TournamentError> {
        let sport = self.sport();
        let handicap = said.and_then(|said| said.handicap).unwrap_or(false);
        let draws_allowed = said.and_then(|said| said.draws_allowed).unwrap_or(false);
        let has_rankings = sport.counts_towards_world_rankings();
        let counting = said.and_then(|said| said.world_rankings);
        if counting == Some(true) && !has_rankings {
            return Err(TournamentError::NoWorldRankings);
        }
        if counting == Some(true) && handicap {
            return Err(TournamentError::HandicapInWorldRankings);
        }
        // Nor does a drawn one say who is better.
        if counting == Some(true) && draws_allowed {
            return Err(TournamentError::DrawsInWorldRankings);
        }
        let advantage = said.and_then(|said| said.advantage).unwrap_or(false);
        if advantage && sport != Sport::GOLF_CROQUET {
            return Err(TournamentError::AdvantageNotGolfCroquet);
        }
        // Each player's handicap is what their target is looked up from, so the handicaps are
        // already counted in the targets, and playing with them as well would count them twice.
        if advantage && handicap {
            return Err(TournamentError::AdvantageWithHandicap);
        }
        // Its players have different targets, so a result says nothing of who is better.
        if counting == Some(true) && advantage {
            return Err(TournamentError::AdvantageInWorldRankings);
        }
        let maximum_hoops = match said.map(|said| &said.maximum_hoops) {
            None | Some(Maybe::Absent) => Some(f64::from(sport.usual_maximum_hoops())),
            Some(Maybe::Null) => None,
            Some(Maybe::Value(most)) => {
                if !most.is_finite() || most.fract() != 0.0 || *most < 1.0 {
                    return Err(TournamentError::MaximumHoopsInvalid);
                }
                Some(*most)
            }
        };
        Ok(CompetitionRules {
            handicap,
            draws_allowed,
            world_rankings: counting
                .unwrap_or(has_rankings && !handicap && !draws_allowed && !advantage),
            maximum_hoops,
            advantage,
        })
    }

    // What the rules of `found` are once it is updated and `said` is what the update says of
    // them. Where the update says no rules at all, they are as they were. Where it says any, every
    // rule is settled as adding a competition settles it, so one the update leaves unsaid takes
    // its default, not the value it had: as the old site settles them.
    //
    // Whether it is Advantage is not changed once the competition has a game kept, archived or
    // withdrawn included: a game of one is kept as a scoring fraction and a game of the other as
    // typed points, and neither can be read as the other. A change to nothing else is not
    // refused for it.
    fn rules_to_update(
        &self,
        found: &CompetitionInTournament,
        said: Option<&CompetitionRulesSaid>,
        has_games: bool,
    ) -> Result<CompetitionRules, TournamentError> {
        let settled = match said {
            None => found.rules.clone(),
            Some(said) => self.rules_for(Some(said))?,
        };
        if has_games && settled.advantage != found.rules.advantage {
            return Err(TournamentError::AdvantageHasGames);
        }
        Ok(settled)
    }

    // The competition `id`, once it is known that it may be updated as the kind `kind` says and
    // called `name`.
    fn competition_to_update(
        &self,
        id: &CompetitionId,
        kind: Kind,
        name: &CompetitionName,
    ) -> Result<&CompetitionInTournament, TournamentError> {
        self.refuse_once_archived()?;
        let found = self.competition_found(id)?;
        if Kind::of(&found.shape) != kind {
            return Err(kind.not_a());
        }
        if found.reference.archived() {
            return Err(TournamentError::CompetitionArchived);
        }
        self.refuse_a_competition_name_taken(id, name)?;
        Ok(found)
    }

    // The slug and the order a test called `name` is given, as a competition is, but without
    // refusing a name another has: two tests between the same teams have the same name.
    fn test_place(
        &self,
        id: &CompetitionId,
        name: &CompetitionName,
    ) -> Result<(Slug, i64), TournamentError> {
        let slug = Slug::from_name(name.as_str()).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .competitions
            .iter()
            .map(|competition| competition.reference.slug().to_string())
            .collect();
        Ok((first_free(&slug, id, &taken), self.next_competition_order()))
    }

    // Whether a test is asked for of the tournament as it is: between two different teams of its
    // own, both in use, on days within the tournament's that start no later than they finish, and
    // in no group where the format has none. A day the test already had (`had`) is not asked
    // whether it is within the tournament's, since a test is not refused for what the tournament
    // became after it was added.
    fn refuse_unless_a_test_can_be(
        &self,
        details: &TestDetails<'_>,
        had: Option<(&str, &str)>,
    ) -> Result<(), TournamentError> {
        if details.first_team == details.second_team {
            return Err(TournamentError::TestAgainstItself);
        }
        // Both teams are found before either is asked whether it is in use, as the old site does,
        // so a test with a team the tournament does not have is refused as that, first.
        let first = self.team_found(details.first_team)?;
        let second = self.team_found(details.second_team)?;
        first.ensure_in_use().map_err(TournamentError::Team)?;
        second.ensure_in_use().map_err(TournamentError::Team)?;
        let starts = day_of(details.starts);
        let finishes = day_of(details.finishes);
        if finishes < starts {
            return Err(TournamentError::TestFinishesBeforeStarts);
        }
        let (had_starts, had_finishes) = had.unzip();
        if had_starts != Some(starts.as_str()) && starts < day_of(self.starts()) {
            return Err(TournamentError::TestStartsBeforeTournament);
        }
        if had_finishes != Some(finishes.as_str()) && finishes > day_of(self.finishes()) {
            return Err(TournamentError::TestFinishesAfterTournament);
        }
        if details.group.is_some() && !self.format().has_groups() {
            return Err(TournamentError::FormatHasNoGroups);
        }
        Ok(())
    }

    /// That a test was added, as `details` say: called by its teams' short names, the first
    /// team's first, found at a slug of that name no other competition has, and given 10,000 more
    /// than the highest order there is.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.NotPlayedByTeams` where it is not played by teams,
    /// `Tournament.CompetitionAlreadyAdded` where another has the id, and whatever a test is
    /// refused for (`refuse_unless_a_test_can_be`) or its rules refuse.
    ///
    /// # Panics
    ///
    /// Never in practice: a name that passes makes a slug, and what is recorded is what a
    /// tournament can apply.
    pub fn add_test(
        &mut self,
        id: &CompetitionId,
        details: &TestDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.refuse_unless_played_by_teams()?;
        if self
            .state()
            .competitions
            .iter()
            .any(|competition| competition.reference.id() == id)
        {
            return Err(TournamentError::CompetitionAlreadyAdded);
        }
        self.refuse_unless_a_test_can_be(details, None)?;
        let settled = self.rules_for(details.rules)?;
        let name = self
            .state()
            .test_name(details.first_team.value(), details.second_team.value())?;
        let (slug, order) = self.test_place(id, &name)?;
        self.record(Event::TestAdded(TestAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            first_team_id: details.first_team.to_string(),
            second_team_id: details.second_team.to_string(),
            slug: slug.to_string(),
            starts: day_of(details.starts),
            finishes: day_of(details.finishes),
            group: details
                .group
                .as_ref()
                .map(|group| group.as_str().to_owned()),
            order: Number::from(order),
            expected_matches: Number::from(details.expected_matches.count()),
            best_of: Number::from(details.best_of.count()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That the test `id` is now as `details` say, asked what a test added is asked, keeping its
    /// slug and its order. What has been played in it is the test's own, so `played` says it: once
    /// it has games in use its teams are fixed, its expected matches are no fewer than the matches
    /// started, and its best-of no fewer than the most games any two players have played. An update
    /// that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once archived,
    /// `Tournament.NoSuchCompetition`, `Tournament.NotATest` for a competition that is not one,
    /// `Tournament.CompetitionArchived` for an archived test, `Tournament.TestHasGames`,
    /// `Tournament.ExpectedMatchesBelowStarted` and `Tournament.BestOfBelowGamesPlayed`, and
    /// whatever a test added is refused for.
    pub fn update_test(
        &mut self,
        id: &CompetitionId,
        details: &TestDetails<'_>,
        played: &TestPlayed,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.competition_found(id)?;
        let CompetitionShape::Test {
            first_team: was_first,
            second_team: was_second,
            starts: was_starts,
            finishes: was_finishes,
            expected_matches: was_expected,
            best_of: was_best_of,
            group: was_group,
        } = &found.shape
        else {
            return Err(TournamentError::NotATest);
        };
        if found.reference.archived() {
            return Err(TournamentError::CompetitionArchived);
        }
        // A day it already starts or finishes on is not asked again whether it is within the
        // tournament's: a test is not refused for what the tournament became after it was added.
        // Unlike add_test there is no played-by-teams check: a tournament holding a test is never
        // changed away from a team format, since update refuses that while anything is held.
        let had_starts = day_of(*was_starts);
        let had_finishes = day_of(*was_finishes);
        self.refuse_unless_a_test_can_be(details, Some((&had_starts, &had_finishes)))?;
        let same_teams = details.first_team == was_first && details.second_team == was_second;
        if !same_teams && played.matches_started > 0 {
            return Err(TournamentError::TestHasGames);
        }
        if details.expected_matches.count() < played.matches_started {
            return Err(TournamentError::ExpectedMatchesBelowStarted);
        }
        if details.best_of.count() < played.most_games_between_two {
            return Err(TournamentError::BestOfBelowGamesPlayed);
        }
        let settled = self.rules_to_update(found, details.rules, played.has_games)?;
        if same_teams
            && found.rules == settled
            && day_of(details.starts) == had_starts
            && day_of(details.finishes) == had_finishes
            && details.expected_matches == *was_expected
            && details.best_of == *was_best_of
            && details.group == *was_group
        {
            return Ok(());
        }
        self.record(Event::TestUpdated(TestUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            first_team_id: details.first_team.to_string(),
            second_team_id: details.second_team.to_string(),
            starts: day_of(details.starts),
            finishes: day_of(details.finishes),
            expected_matches: Number::from(details.expected_matches.count()),
            best_of: Number::from(details.best_of.count()),
            group: details
                .group
                .as_ref()
                .map(|group| group.as_str().to_owned()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That a block called `name`, the best of `best_of`, was added, played in `rounds`. Its
    /// players level on matches won are told apart by `tie_break`, and by what a block goes by
    /// unless it is told otherwise where none is said.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.PlayedByTeams` where it is played by teams,
    /// `Tournament.CompetitionAlreadyAdded` where another has the id,
    /// `Tournament.CompetitionNameTaken` where another has the name, and whatever its rules
    /// refuse.
    ///
    /// # Panics
    ///
    /// Never in practice: a name that passes makes a slug, and what is recorded is what a
    /// tournament can apply.
    #[allow(clippy::too_many_arguments)]
    pub fn add_block(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        best_of: BestOf,
        rounds: Rounds,
        rules: Option<&CompetitionRulesSaid>,
        tie_break: Option<TieBreak>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let (slug, order) = self.place_for(id, name)?;
        let settled = self.rules_for(rules)?;
        self.record(Event::BlockAdded(BlockAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            slug: slug.to_string(),
            order: Number::from(order),
            best_of: Number::from(best_of.count()),
            rounds: Number::from(rounds.count()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            tie_break: tie_break.unwrap_or(TieBreak::UNLESS_TOLD).code().to_owned(),
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That a knockout called `name`, with a draw of `draw`'s shape, was added.
    ///
    /// # Errors
    ///
    /// As `add_block`.
    ///
    /// # Panics
    ///
    /// Never in practice: see `add_block`.
    pub fn add_knockout(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        draw: &KnockoutDraw,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let (slug, order) = self.place_for(id, name)?;
        let settled = self.rules_for(rules)?;
        self.record(Event::KnockoutAdded(KnockoutAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            slug: slug.to_string(),
            losers_of_competition_id: None,
            order: Number::from(order),
            places: Number::from(draw.places()),
            losers_of_round: None,
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            rounds: draw
                .rounds()
                .iter()
                .map(|round| Number::from(round.count()))
                .collect(),
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That a knockout called `name` was added to take the losers of the round `round` of the
    /// knockout `from`, the first round being 0 and the final not one that has losers to send
    /// on. It has a place for each match of that round, every round of it the best of 1. It is
    /// played and counted as the knockout it takes losers from when no rules are said. Where
    /// rules are said, they are said whole, as an added competition's are, and one left unsaid
    /// takes its default rather than its source's value: the old site settles them so, and a
    /// handicap knockout's losers play with handicaps only where the rules say so.
    ///
    /// # Errors
    ///
    /// As `add_block`, and `Tournament.NoSuchCompetition`, `Tournament.NotAKnockout`,
    /// `Tournament.CompetitionArchived` and `Tournament.NoSuchRound` for what it takes losers
    /// from.
    ///
    /// # Panics
    ///
    /// Never in practice: see `add_block`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_losers_knockout(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        from: &CompetitionId,
        round: f64,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let source = self.competition_found(from)?;
        let CompetitionShape::Knockout { draw, .. } = &source.shape else {
            return Err(TournamentError::NotAKnockout);
        };
        if source.reference.archived() {
            return Err(TournamentError::CompetitionArchived);
        }
        // The round is a whole number of the knockout's rounds before its last, as the old site
        // asks it, so a fraction is no round at all rather than being cut to one.
        let last = draw.rounds().len().saturating_sub(1);
        #[allow(clippy::cast_precision_loss)]
        if round.fract() != 0.0 || round < 0.0 || round >= last as f64 {
            return Err(TournamentError::NoSuchRound);
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let index = round as u32;
        let places = draw.places() >> (index + 1);
        let (source_rules, rounds_of_losers) = (source.rules.clone(), places.trailing_zeros());
        let (slug, order) = self.place_for(id, name)?;
        let said = rules
            .cloned()
            .unwrap_or_else(|| CompetitionRulesSaid::of(&source_rules));
        let settled = self.rules_for(Some(&said))?;
        self.record(Event::KnockoutAdded(KnockoutAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            slug: slug.to_string(),
            losers_of_competition_id: Some(from.to_string()),
            order: Number::from(order),
            places: Number::from(places),
            losers_of_round: Some(Number::from(index)),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            rounds: (0..rounds_of_losers).map(|_| Number::from(1)).collect(),
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That a Swiss called `name`, the best of `best_of`, was added.
    ///
    /// # Errors
    ///
    /// As `add_block`.
    ///
    /// # Panics
    ///
    /// Never in practice: see `add_block`.
    pub fn add_swiss(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        best_of: BestOf,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let (slug, order) = self.place_for(id, name)?;
        let settled = self.rules_for(rules)?;
        self.record(Event::SwissAdded(SwissAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            slug: slug.to_string(),
            order: Number::from(order),
            best_of: Number::from(best_of.count()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That the block `id` is now called `name`, is the best of `best_of` and is played in
    /// `rounds`. Its slug and its order are kept, and so is its tie break where `tie_break`
    /// says none. An update that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.NoSuchCompetition`, `Tournament.NotABlock`,
    /// `Tournament.CompetitionArchived`, `Tournament.CompetitionNameTaken`, and whatever its
    /// rules refuse.
    #[allow(clippy::too_many_arguments)]
    pub fn update_block(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        best_of: BestOf,
        rounds: Rounds,
        has_games: bool,
        rules: Option<&CompetitionRulesSaid>,
        tie_break: Option<TieBreak>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let found = self.competition_to_update(id, Kind::Block, name)?;
        let CompetitionShape::Block {
            best_of: was_best_of,
            rounds: was_rounds,
            tie_break: was_tie_break,
        } = found.shape
        else {
            return Ok(());
        };
        let settled = self.rules_to_update(found, rules, has_games)?;
        let settled_tie_break = tie_break.unwrap_or(was_tie_break);
        if found.reference.name() == name
            && was_best_of == best_of
            && was_rounds == rounds
            && was_tie_break == settled_tie_break
            && found.rules == settled
        {
            return Ok(());
        }
        self.record(Event::BlockUpdated(BlockUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            best_of: Number::from(best_of.count()),
            rounds: Number::from(rounds.count()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            tie_break: settled_tie_break.code().to_owned(),
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That the knockout `id` is now called `name` and has a draw of `draw`'s shape. A draw can
    /// be changed after games are played in it, but not so as to move a player who has games,
    /// nor so as to make a round with a decided match a shorter best-of, nor so as to change a
    /// round when a game has been played in a later one: the players of a later round are
    /// whoever won the matches before it. Where each player is in the draw, and which rounds
    /// have been played, are not the tournament's to know, so whatever asks says.
    ///
    /// # Errors
    ///
    /// As `update_block` for who asks and what it is, and what the draw may not be changed to.
    #[allow(clippy::too_many_arguments)]
    pub fn update_knockout(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        draw: &KnockoutDraw,
        moves_a_player_with_games: bool,
        played: &KnockoutRoundsPlayed,
        has_games: bool,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let found = self.competition_to_update(id, Kind::Knockout, name)?;
        let CompetitionShape::Knockout {
            draw: was_draw,
            losers_of,
        } = &found.shape
        else {
            return Ok(());
        };
        let draw_changed = was_draw != draw;
        // The knockouts that take its losers have a place for each match of the round they take
        // them from, which a draw of another size would change.
        if draw.places() != was_draw.places()
            && self.state().competitions.iter().any(|other| {
                matches!(&other.shape, CompetitionShape::Knockout { losers_of: Some(taking), .. }
                    if taking.competition_id == *id)
            })
        {
            return Err(TournamentError::KnockoutHasLosersKnockouts);
        }
        // Its places are however many lose the round it takes the losers of.
        if losers_of.is_some() && draw.places() != was_draw.places() {
            return Err(TournamentError::LosersKnockoutPlacesFixed);
        }
        if draw_changed && moves_a_player_with_games {
            return Err(TournamentError::KnockoutPlayerHasGames);
        }
        // Decided first: a round that was shortened under a decided match is the more specific
        // thing to tell whoever asked.
        for (round, was) in was_draw.rounds().iter().enumerate() {
            let Some(now) = draw.rounds().get(round) else {
                continue;
            };
            if now != was
                && now.count() < was.count()
                && played.rounds_with_decided_match.contains(&(round as u64))
            {
                return Err(TournamentError::KnockoutRoundHasDecidedMatch);
            }
        }
        for (round, was) in was_draw.rounds().iter().enumerate() {
            let Some(now) = draw.rounds().get(round) else {
                continue;
            };
            if now != was
                && played
                    .rounds_with_games
                    .iter()
                    .any(|later| *later > round as u64)
            {
                return Err(TournamentError::KnockoutLaterRoundHasGames);
            }
        }
        let settled = self.rules_to_update(found, rules, has_games)?;
        if found.reference.name() == name && !draw_changed && found.rules == settled {
            return Ok(());
        }
        self.record(Event::KnockoutUpdated(KnockoutUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            places: Number::from(draw.places()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            rounds: draw
                .rounds()
                .iter()
                .map(|round| Number::from(round.count()))
                .collect(),
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    /// That the Swiss `id` is now called `name` and is the best of `best_of`. Its slug and its
    /// order are kept. An update that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// As `update_block`, with `Tournament.NotASwiss`.
    #[allow(clippy::too_many_arguments)]
    pub fn update_swiss(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        best_of: BestOf,
        has_games: bool,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        let found = self.competition_to_update(id, Kind::Swiss, name)?;
        let CompetitionShape::Swiss { best_of: was } = found.shape else {
            return Ok(());
        };
        let settled = self.rules_to_update(found, rules, has_games)?;
        if found.reference.name() == name && was == best_of && found.rules == settled {
            return Ok(());
        }
        self.record(Event::SwissUpdated(SwissUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: name.to_string(),
            best_of: Number::from(best_of.count()),
            handicap: settled.handicap,
            draws_allowed: settled.draws_allowed,
            world_rankings: settled.world_rankings,
            maximum_hoops: maximum_hoops_written(settled.maximum_hoops),
            advantage: Some(settled.advantage),
        }));
        Ok(())
    }

    // What an archived competition called `name` is renamed to: the name with the first number
    // from 1 after it that no competition has, archived or not, so that a number is never given
    // twice. The first unused number and not one more than the highest, so that a number left
    // free by a competition that was renamed is used again.
    fn name_freed_for(&self, name: &CompetitionName) -> String {
        let taken: Vec<String> = self
            .state()
            .competitions
            .iter()
            .map(|competition| competition.reference.name().to_string())
            .collect();
        (1..)
            .map(|number| {
                name.numbered(number)
                    .expect("a number that is not too large fits a name")
                    .to_string()
            })
            .find(|candidate| !taken.iter().any(|other| same_name(other, candidate)))
            .expect("some number is free")
    }

    /// That the competition `id` is set aside. A block, a knockout or a Swiss is, whether or not
    /// it has games: they are kept with it, and come back when it is restored. It is out of the
    /// way, so it is put last, given a step more than the highest order there is, and keeps that
    /// order if it is restored. It is renamed with a number after its name, so that the name is
    /// free for the competition that was meant. Archiving one that is archived records nothing.
    /// A test is the exception to whether it has games: one with a match started is kept in use,
    /// since its games are between its teams' players, so `played` says how far it has got.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.NoSuchCompetition`,
    /// `Tournament.KnockoutHasLosersKnockoutsInUse` where a knockout in use takes its losers, and
    /// `Tournament.TestHasGamesInUse` for a test with a match started.
    pub fn archive_competition(
        &mut self,
        id: &CompetitionId,
        played: &TestPlayed,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.competition_found(id)?;
        if found.reference.archived() {
            return Ok(());
        }
        // A knockout in use takes its losers from this one, and would be left waiting on them
        // for good.
        if self.state().competitions.iter().any(|other| {
            !other.reference.archived()
                && matches!(&other.shape, CompetitionShape::Knockout { losers_of: Some(taking), .. }
                    if taking.competition_id == *id)
        }) {
            return Err(TournamentError::KnockoutHasLosersKnockoutsInUse);
        }
        // A test with a match started is between players who have played in it, and so is not set
        // aside.
        if matches!(found.shape, CompetitionShape::Test { .. }) && played.matches_started > 0 {
            return Err(TournamentError::TestHasGamesInUse);
        }
        let renamed = self.name_freed_for(found.reference.name());
        self.record(Event::CompetitionArchived(CompetitionArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            name: Some(renamed),
            order: Number::from(self.next_competition_order()),
        }));
        Ok(())
    }

    /// That the competition `id` is moved a place among those not archived: up to just before
    /// the one above it, or down to just after the one below. It is given the order halfway
    /// between the two it now comes between, rounded down, and nothing else moves. Put first, it
    /// is given half the order of the one it comes before, and put last, a step more than the
    /// highest order there is.
    ///
    /// An archived competition keeps its order and still counts, so the room between two
    /// competitions ends at one lying between them. Where there is no whole number left in the
    /// room, every competition is spaced out again first, a step apart in the order they are in.
    /// Moving the first up or the last down records nothing, since there is nowhere for it to
    /// go.
    ///
    /// # Errors
    ///
    /// As `archive_competition`, and `Tournament.CompetitionArchived` for an archived
    /// competition.
    ///
    /// # Panics
    ///
    /// Never in practice: once the competitions are spaced out there is room to move into.
    pub fn move_competition(
        &mut self,
        id: &CompetitionId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.competition_found(id)?.reference.archived() {
            return Err(TournamentError::CompetitionArchived);
        }
        let in_use: Vec<&CompetitionInTournament> = self
            .competitions_by_order()
            .into_iter()
            .filter(|competition| !competition.reference.archived())
            .collect();
        let place = in_use
            .iter()
            .position(|competition| competition.reference.id() == id)
            .expect("a competition there is, not archived, is in use");
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))
        .map(|competition| competition.reference.id().clone());
        let Some(passed) = passed else {
            return Ok(());
        };
        let order_past_passed = |tournament: &Self| {
            let all = tournament.competitions_by_order();
            let orders: Vec<i64> = all
                .iter()
                .map(|competition| competition.reference.order())
                .collect();
            let at = all
                .iter()
                .position(|competition| *competition.reference.id() == passed)
                .expect("the competition passed is one of the competitions");
            order_past(&orders, at, direction)
        };
        let mut order = order_past_passed(self);
        if order.is_none() {
            let competition_ids = self
                .competitions_by_order()
                .iter()
                .map(|competition| competition.reference.id().to_string())
                .collect();
            self.record(Event::CompetitionsSpacedOut(CompetitionsSpacedOut {
                created_by: by.account().to_string(),
                occurred_at: at.to_iso_string(),
                competition_ids,
            }));
            order = order_past_passed(self);
        }
        let order = order.expect("spaced out, there is room to move into");
        self.record(Event::CompetitionMoved(CompetitionMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the archived competition `id` is restored, with the name it was renamed to when it was
    /// archived, as the old site keeps it: a test renamed by its team while archived keeps its old
    /// name. One that is not records nothing.
    ///
    /// # Errors
    ///
    /// As `archive_competition`, and `Tournament.LosersKnockoutSourceArchived` for a knockout
    /// whose losers come from one that is archived.
    pub fn restore_competition(
        &mut self,
        id: &CompetitionId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.competition_found(id)?;
        if !found.reference.archived() {
            return Ok(());
        }
        // A test is between two teams, and one archived since the test was would leave it against a
        // team that is out of the way.
        if let CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } = &found.shape
        {
            self.team_found(first_team)?
                .ensure_in_use()
                .map_err(TournamentError::Team)?;
            self.team_found(second_team)?
                .ensure_in_use()
                .map_err(TournamentError::Team)?;
        }
        // A losers knockout waits on the knockout it takes losers from, which an archived one no
        // longer plays.
        if let CompetitionShape::Knockout {
            losers_of: Some(taking),
            ..
        } = &found.shape
            && self
                .competition_found(&taking.competition_id)?
                .reference
                .archived()
        {
            return Err(TournamentError::LosersKnockoutSourceArchived);
        }
        self.record(Event::CompetitionRestored(CompetitionRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            competition_id: id.to_string(),
        }));
        Ok(())
    }

    /// Its teams, lowest order first, the archived after all the others whatever their order.
    #[must_use]
    pub fn teams(&self) -> Vec<&Team> {
        let mut in_order: Vec<&Team> = self.state().teams.iter().collect();
        in_order.sort_by_key(|team| team.order());
        in_order
            .iter()
            .copied()
            .filter(|team| !team.archived())
            .chain(in_order.iter().copied().filter(|team| team.archived()))
            .collect()
    }

    fn team_found(&self, id: &TeamId) -> Result<&Team, TournamentError> {
        self.state()
            .teams
            .iter()
            .find(|team| team.id() == id)
            .ok_or(TournamentError::NoSuchTeam)
    }

    // The team `teamId` and its player `id`, once the team is found and in use, and the player is
    // one the team has.
    fn team_player_found(
        &self,
        team_id: &TeamId,
        id: &TeamPlayerId,
    ) -> Result<(&Team, &TeamPlayer), TournamentError> {
        let team = self.team_found(team_id)?;
        team.ensure_in_use().map_err(TournamentError::Team)?;
        let player = team
            .player_written(id.value())
            .ok_or(TournamentError::NoSuchTeamPlayer)?;
        Ok((team, player))
    }

    // What a team player is asked of when it is changed by a manager of a tournament not archived.
    fn team_player_to_change(
        &self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        by: &Asker,
    ) -> Result<(&Team, &TeamPlayer), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.team_player_found(team_id, id)
    }

    // Another team's name or short name, archived or not, however it is capitalised: two teams
    // called alike could not be told apart, nor two tests called by the same short names. Name
    // first, then short name, for each other team in turn.
    fn refuse_a_team_name_taken(&self, team: &Team) -> Result<(), TournamentError> {
        for other in self
            .state()
            .teams
            .iter()
            .filter(|other| other.id() != team.id())
        {
            if same_name(&other.name().to_string(), &team.name().to_string()) {
                return Err(TournamentError::TeamNameTaken);
            }
            if same_name(
                &other.short_name().to_string(),
                &team.short_name().to_string(),
            ) {
                return Err(TournamentError::TeamShortNameTaken);
            }
        }
        Ok(())
    }

    // Another player in `team` with the player's name, archived or not, however it is
    // capitalised. A player in another team may have it, since a player is always chosen from
    // their team.
    fn refuse_a_team_player_name_taken(
        team: &Team,
        player: &TeamPlayer,
    ) -> Result<(), TournamentError> {
        let name = player.name().to_string();
        if team
            .players()
            .iter()
            .any(|other| other.id() != player.id() && same_name(&other.name().to_string(), &name))
        {
            return Err(TournamentError::TeamPlayerNameTaken);
        }
        Ok(())
    }

    // A step more than the highest order there is, for a team put last.
    fn next_team_order(&self) -> i64 {
        order_after(self.state().teams.iter().map(Team::order))
    }

    // Refused where the tournament is not played by teams, which is where it has teams.
    fn refuse_unless_played_by_teams(&self) -> Result<(), TournamentError> {
        if self.format().is_team_format() {
            Ok(())
        } else {
            Err(TournamentError::NotPlayedByTeams)
        }
    }

    /// That a team was added, as `details` say, found at a slug of its short name that no other team
    /// has, and given a step more than the highest order there is.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once archived,
    /// `Tournament.NotPlayedByTeams` where it is not played by teams, the team's own rules,
    /// `Tournament.TeamAlreadyAdded` where another team has the id, and `Tournament.TeamNameTaken`
    /// or `Tournament.TeamShortNameTaken` where another has the name or short name.
    ///
    /// # Panics
    ///
    /// Never in practice: a team's own rules have it made as a slug.
    pub fn add_team(
        &mut self,
        id: &TeamId,
        details: &TeamDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.refuse_unless_played_by_teams()?;
        Team::ensure_valid(details).map_err(TournamentError::Team)?;
        if self.state().teams.iter().any(|team| team.id() == id) {
            return Err(TournamentError::TeamAlreadyAdded);
        }
        let short = Slug::from_name(details.short_name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .teams
            .iter()
            .map(|team| team.slug().to_string())
            .collect();
        let slug = first_free(&short, id, &taken);
        #[allow(clippy::cast_precision_loss)]
        let team = Team::from(
            id.clone(),
            details,
            slug.clone(),
            self.next_team_order() as f64,
        )
        .map_err(TournamentError::Team)?;
        self.refuse_a_team_name_taken(&team)?;
        self.record(Event::TeamAdded(TeamAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
            flag: team.flag().map(ToString::to_string),
            slug: slug.to_string(),
            order: Number::from(team.order()),
        }));
        Ok(())
    }

    /// That the team `id` is now as `details` say, keeping its slug, its order and its players. An
    /// update that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// As `add_team` for who asks and whether it is archived, `Tournament.NoSuchTeam`, the team's
    /// own refusal of the update (`Team.Archived` for an archived team), and the name or short name
    /// taken by another team.
    pub fn update_team(
        &mut self,
        id: &TeamId,
        details: &TeamDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.team_found(id)?;
        let team = found.update(details).map_err(TournamentError::Team)?;
        self.refuse_a_team_name_taken(&team)?;
        if team.name() == found.name()
            && team.short_name() == found.short_name()
            && team.flag().map(ToString::to_string) == found.flag().map(ToString::to_string)
        {
            return Ok(());
        }
        self.record(Event::TeamUpdated(TeamUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
            flag: team.flag().map(ToString::to_string),
        }));
        Ok(())
    }

    /// That the team `id` is set aside, with its players. A team in a test that is not archived is
    /// refused, since the test would then be against a team no longer there. It is put last, as an
    /// archived player is. Archiving one that is archived records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team`, for who asks and whether it is archived, `Team.InATest` for a team in a
    /// test, and `Tournament.NoSuchTeam`.
    pub fn archive_team(
        &mut self,
        id: &TeamId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.team_found(id)?;
        if found.archived() {
            return Ok(());
        }
        let in_a_test = self.state().competitions.iter().any(|competition| {
            !competition.reference.archived()
                && matches!(
                    &competition.shape,
                    CompetitionShape::Test { first_team, second_team, .. }
                        if first_team == id || second_team == id
                )
        });
        found.archive(in_a_test).map_err(TournamentError::Team)?;
        self.record(Event::TeamArchived(TeamArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            order: Number::from(self.next_team_order()),
        }));
        Ok(())
    }

    /// That the archived team `id` is restored. One that is not records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team`, for who asks and whether it is archived, and `Tournament.NoSuchTeam`.
    pub fn restore_team(
        &mut self,
        id: &TeamId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.team_found(id)?.archived() {
            return Ok(());
        }
        self.record(Event::TeamRestored(TeamRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the team `id` is moved a place among those not archived, as a player is: given the order
    /// halfway between the two it now comes between, with every team spaced out again first where
    /// there is no room. Moving the first up or the last down records nothing.
    ///
    /// # Errors
    ///
    /// As `restore_team`, and `Team.Archived` for an archived team.
    ///
    /// # Panics
    ///
    /// Never in practice: once the teams are spaced out there is room to move into.
    pub fn move_team(
        &mut self,
        id: &TeamId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.team_found(id)?
            .ensure_movable()
            .map_err(TournamentError::Team)?;
        let Some(order) = self.moved_team_order(id, direction, by, at) else {
            return Ok(());
        };
        self.record(Event::TeamMoved(TeamMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // The order a team moved past its neighbour is given, spacing the teams out first where there is
    // no room, as `movePlayer` does; nothing where there is nowhere for it to go.
    fn moved_team_order(
        &mut self,
        id: &TeamId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Option<i64> {
        let in_use = self.ordered_teams(|team| !team.archived());
        let place = in_use.iter().position(|written| written == id.value())?;
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))?
        .clone();
        let order_past_passed = |tournament: &Self| {
            let all = tournament.ordered_teams(|_| true);
            let orders: Vec<i64> = all
                .iter()
                .map(|written| {
                    tournament
                        .state()
                        .team_written(written)
                        .map_or(0, Team::order)
                })
                .collect();
            let at = all.iter().position(|written| *written == passed)?;
            order_past(&orders, at, direction)
        };
        match order_past_passed(self) {
            Some(order) => Some(order),
            None => {
                let team_ids = self.ordered_teams(|_| true);
                self.record(Event::TeamsSpacedOut(TeamsSpacedOut {
                    created_by: by.account().to_string(),
                    occurred_at: at.to_iso_string(),
                    team_ids,
                }));
                order_past_passed(self)
            }
        }
    }

    // The ids of the teams in the order they are listed, lowest order first and the archived
    // among those at their own place, that `keep` says.
    fn ordered_teams(&self, keep: impl Fn(&Team) -> bool) -> Vec<String> {
        let mut teams: Vec<&Team> = self
            .state()
            .teams
            .iter()
            .filter(|team| keep(team))
            .collect();
        teams.sort_by_key(|team| team.order());
        teams.iter().map(|team| team.id().to_string()).collect()
    }

    /// That a player was added to the team `team_id`, as `details` say, given a step more than the
    /// highest order in the team, and found at a slug of their name that no player of any team has.
    ///
    /// # Errors
    ///
    /// As `add_team` for who asks and whether it is archived, `Tournament.NoSuchTeam`,
    /// `Team.Archived` where the team is archived, the player's own rules, `Tournament.TeamPlayerAlreadyAdded`
    /// where a player in any team has the id, and `Team.PlayerNameTaken` where another in the team has
    /// the name.
    ///
    /// # Panics
    ///
    /// Never in practice: see `add_player`.
    pub fn add_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        details: &TeamPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let team = self.team_found(team_id)?;
        team.ensure_in_use().map_err(TournamentError::Team)?;
        let details = known_in_the_rankings_of_team(details);
        TeamPlayer::ensure_valid(&details).map_err(TournamentError::TeamPlayer)?;
        let name = Slug::from_name(details.name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .teams
            .iter()
            .flat_map(|each| {
                each.players()
                    .into_iter()
                    .map(|other| other.slug().to_string())
            })
            .collect();
        let slug = first_free(&name, id, &taken);
        #[allow(clippy::cast_precision_loss)]
        let player = TeamPlayer::from(
            id.clone(),
            &details,
            slug.clone(),
            order_after(team.players().iter().map(|other| other.order())) as f64,
        )
        .map_err(TournamentError::TeamPlayer)?;
        if self
            .state()
            .teams
            .iter()
            .any(|each| each.player_written(id.value()).is_some())
        {
            return Err(TournamentError::TeamPlayerAlreadyAdded);
        }
        Self::refuse_a_team_player_name_taken(team, &player)?;
        self.record(Event::TeamPlayerAdded(TeamPlayerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            name: player.name().to_string(),
            slug: slug.to_string(),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            order: Number::from(player.order()),
        }));
        Ok(())
    }

    /// That the player `id` of the team `team_id` now has the details given. An update that changes
    /// nothing records nothing.
    ///
    /// # Errors
    ///
    /// As `add_team_player` for who asks and the team, `Tournament.NoSuchTeam`, `Team.NoSuchPlayer`,
    /// the player's own refusal (`TeamPlayer.Archived` for an archived one), and
    /// `Team.PlayerNameTaken`.
    pub fn update_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        details: &TeamPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (team, found) = self.team_player_to_change(team_id, id, by)?;
        let player = found
            .update(&known_in_the_rankings_of_team(details))
            .map_err(TournamentError::TeamPlayer)?;
        Self::refuse_a_team_player_name_taken(team, &player)?;
        if player.name() == found.name()
            && player.world_ranking_name().map(ToString::to_string)
                == found.world_ranking_name().map(ToString::to_string)
        {
            return Ok(());
        }
        self.record(Self::team_player_updated(team_id, &player, by, at));
        Ok(())
    }

    fn team_player_updated(
        team_id: &TeamId,
        player: &TeamPlayer,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Event {
        Event::TeamPlayerUpdated(TeamPlayerUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
        })
    }

    /// That the player `id` of the team `team_id` is set aside. Whether they have played games is
    /// not the tournament's to know, so whatever asks says, and the player refuses if they have. They
    /// are put last in their team. Archiving one who is archived records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team_player`, and `TeamPlayer.HasGames` for a player who has played games.
    pub fn archive_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        has_played_games: bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (team, found) = self.team_player_to_change(team_id, id, by)?;
        if found.archived() {
            return Ok(());
        }
        found
            .archive(has_played_games)
            .map_err(TournamentError::TeamPlayer)?;
        let order = order_after(team.players().iter().map(|other| other.order()));
        self.record(Event::TeamPlayerArchived(TeamPlayerArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the archived player `id` of the team `team_id` is restored. One who is not records
    /// nothing.
    ///
    /// # Errors
    ///
    /// As `update_team_player`.
    pub fn restore_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (_, found) = self.team_player_to_change(team_id, id, by)?;
        if !found.archived() {
            return Ok(());
        }
        self.record(Event::TeamPlayerRestored(TeamPlayerRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the player `id` of the team `team_id` is moved a place among the team's players not
    /// archived, as a tournament's player is. Another team's players are no part of it.
    ///
    /// # Errors
    ///
    /// As `update_team_player`, and `TeamPlayer.Archived` for an archived player.
    ///
    /// # Panics
    ///
    /// Never in practice: once the team's players are spaced out there is room to move into.
    pub fn move_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (_, found) = self.team_player_to_change(team_id, id, by)?;
        found.ensure_in_use().map_err(TournamentError::TeamPlayer)?;
        let Some(order) = self.moved_team_player_order(team_id, id, direction, by, at) else {
            return Ok(());
        };
        self.record(Event::TeamPlayerMoved(TeamPlayerMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // The order a player of a team moved past their neighbour is given, spacing the team's players out
    // first where there is no room.
    fn moved_team_player_order(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Option<i64> {
        let in_use = self.ordered_team_players(team_id, |player| !player.archived());
        let place = in_use.iter().position(|written| written == id.value())?;
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))?
        .clone();
        let order_past_passed = |tournament: &Self| {
            let all = tournament.ordered_team_players(team_id, |_| true);
            let orders: Vec<i64> = all
                .iter()
                .map(|written| {
                    tournament
                        .team_player_order(team_id, written)
                        .unwrap_or_default()
                })
                .collect();
            let at = all.iter().position(|written| *written == passed)?;
            order_past(&orders, at, direction)
        };
        match order_past_passed(self) {
            Some(order) => Some(order),
            None => {
                let player_ids = self.ordered_team_players(team_id, |_| true);
                self.record(Event::TeamPlayersSpacedOut(TeamPlayersSpacedOut {
                    created_by: by.account().to_string(),
                    occurred_at: at.to_iso_string(),
                    team_id: team_id.to_string(),
                    player_ids,
                }));
                order_past_passed(self)
            }
        }
    }

    // The ids of the team's players in the order they are listed, lowest order first, among those
    // `keep` says.
    fn ordered_team_players(
        &self,
        team_id: &TeamId,
        keep: impl Fn(&TeamPlayer) -> bool,
    ) -> Vec<String> {
        let Some(team) = self.state().team_written(team_id.value()) else {
            return Vec::new();
        };
        let mut players: Vec<&TeamPlayer> = team
            .players()
            .into_iter()
            .filter(|player| keep(player))
            .collect();
        players.sort_by_key(|player| player.order());
        players
            .iter()
            .map(|player| player.id().to_string())
            .collect()
    }

    fn team_player_order(&self, team_id: &TeamId, written: &str) -> Option<i64> {
        self.state()
            .team_written(team_id.value())?
            .player_written(written)
            .map(TeamPlayer::order)
    }

    /// That the player `id` of the team `team_id` now has the world ranking name `world_ranking_name`,
    /// their name where it is blank, and nothing else changed. Changing it to what it is records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManagerOrRankingOfficer` unless `by` may change world ranking names,
    /// `Tournament.Archived` once archived, `Tournament.NoWorldRankings` where the sport has none,
    /// `Tournament.NoSuchTeam`, `Team.Archived`, `Team.NoSuchPlayer`, and the player's own refusal.
    pub fn change_team_player_world_ranking_name(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        world_ranking_name: &str,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        if !self.may_change_world_ranking_names(by) {
            return Err(TournamentError::NotAManagerOrRankingOfficer);
        }
        self.refuse_once_archived()?;
        if !self.sport().has_world_rankings() {
            return Err(TournamentError::NoWorldRankings);
        }
        let (_, found) = self.team_player_found(team_id, id)?;
        let name = found.name().to_string();
        let player = found
            .update(&known_in_the_rankings_of_team(&TeamPlayerDetails {
                name: &name,
                world_ranking_name: Some(world_ranking_name),
            }))
            .map_err(TournamentError::TeamPlayer)?;
        if player.world_ranking_name().map(ToString::to_string)
            == found.world_ranking_name().map(ToString::to_string)
        {
            return Ok(());
        }
        self.record(Self::team_player_updated(team_id, &player, by, at));
        Ok(())
    }

    /// That the tournament is set aside. Archiving it again records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    pub fn archive(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentArchived(TournamentArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// That the tournament is as it was before it was archived. Restoring one that is not
    /// archived records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    pub fn restore(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if !self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentRestored(TournamentRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// Refused unless `by` may write its notes: add one, edit one or delete one. Only its
    /// managers may, and not once it is archived. It records nothing, since a note is kept in a
    /// stream of its own, so that a long one is not read on every page of the tournament;
    /// whatever writes a note asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    pub fn allow_writing_manager_notes(&self, by: &Asker) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()
    }

    /// Refused unless commentary may be written on it: a commentary started, its title changed,
    /// or a comment added, edited or deleted. Any account may, since commentary is anybody's to
    /// write and not a change only a manager may make, but not once it is archived. It records
    /// nothing, since a commentary is kept in a stream of its own; whatever writes commentary
    /// asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.Archived` once it is archived.
    pub fn allow_writing_commentary(&self) -> Result<(), TournamentError> {
        self.refuse_once_archived()
    }

    // Asked before anything else, so that somebody who may not ask is told no more than that,
    // whatever they asked for.
    fn refuse_unless_manager(&self, by: &Asker) -> Result<(), TournamentError> {
        if self.may_manage(by) {
            Ok(())
        } else {
            Err(TournamentError::NotAManager)
        }
    }

    fn refuse_once_archived(&self) -> Result<(), TournamentError> {
        if self.archived() {
            Err(TournamentError::Archived)
        } else {
            Ok(())
        }
    }
}
