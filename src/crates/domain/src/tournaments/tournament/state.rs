//! What a tournament is, as what has happened to it leaves it: how each recorded event is applied,
//! and the readings of each kind of event that the tournament makes of it.

// Each kind of event applied, and what is read of them, in a module of its own.
mod competitions;
mod names;
mod players;
mod teams;
mod the_tournament;

use std::fmt;
use std::str::FromStr;

use super::competition_in_tournament::CompetitionInTournament;
use super::competition_in_tournament::CompetitionRules;
use super::competition_in_tournament::CompetitionShape;
use super::competition_reference::CompetitionReference;
use super::competition_reference::CompetitionReferenceDetails;
use super::error::TournamentError;
use super::id::TournamentKind;
use super::world_ranking_renames::Renamed;
use crate::accounts::account::AccountId;
use crate::aggregate_root::State;
use crate::events::{Event, Maybe, Number};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::team::Team;
use crate::tournaments::team_player::TeamPlayer;
use crate::tournaments::tournament_player::TournamentPlayer;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::countries::Countries;
use crate::tournaments::value_objects::country::Country;
use crate::tournaments::value_objects::region::Region;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::tournament_address::TournamentAddress;
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use crate::tournaments::value_objects::website::Website;
use crate::validation::Code;
pub(super) use competitions::{
    Kind, competition_id, day_of, maximum_hoops_written, reference_with, written_number,
};
pub(super) use names::{
    known_in_the_rankings, known_in_the_rankings_of_team, same_in_the_rankings, same_name,
    same_player,
};
pub(super) use the_tournament::{address_for, creation, settle};

#[derive(Debug, Clone)]
pub(super) struct Settled {
    pub(super) website: Website,
    pub(super) name: TournamentName,
    pub(super) starts: ReadOnlyDate,
    pub(super) finishes: ReadOnlyDate,
    pub(super) format: TournamentFormat,
    pub(super) sport: Sport,
    pub(super) country: Country,
    pub(super) region: Option<Region>,
    pub(super) subtitle: Option<TournamentSubtitle>,
    // As it was kept, which is nothing for a tournament kept before it was said: an update of
    // what has not changed was then recorded, since the field was never written.
    pub(super) level_tests_drawn: Option<bool>,
    pub(super) national: bool,
    pub(super) international: bool,
    pub(super) address: TournamentAddress,
}

// What a tournament is, as an event writes it, so that two writings are the same when every
// field is, and an update that changes nothing records nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Written {
    pub(super) name: String,
    pub(super) starts: String,
    pub(super) finishes: String,
    pub(super) format: String,
    pub(super) sport: String,
    pub(super) country: String,
    pub(super) region: Option<String>,
    pub(super) subtitle: Option<String>,
    pub(super) level_tests_drawn: Option<bool>,
    pub(super) national: bool,
    pub(super) international: bool,
    pub(super) address: String,
}

impl Settled {
    pub(super) fn written(&self) -> Written {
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
    pub(super) settled: Option<Settled>,
    // By the order the players were first added in, which is how players of the same order
    // are told apart. How they are listed is `Tournament::players`.
    pub(super) players: Vec<TournamentPlayer>,
    // By the order the competitions were first added in, as the players are. How they are
    // listed is `Tournament::competitions`.
    pub(super) competitions: Vec<CompetitionInTournament>,
    // By the order the teams were first added in, as the players are. How they are listed is
    // `Tournament::teams`.
    pub(super) teams: Vec<Team>,
    // Every address it has been found at, the first first, each once.
    pub(super) addresses: Vec<TournamentAddress>,
    pub(super) archived: bool,
    // In the order they were made.
    pub(super) managers: Vec<AccountId>,
    pub(super) scorers: Vec<AccountId>,
    // The changes of its players' world ranking names that no account caused, in the order they
    // were recorded (`world_ranking_renames.feature`). Kept as the events are applied, as
    // everything else here is, so that the tournament tells them from its own stream and needs no
    // table of its own to be made again.
    pub(super) renames: Vec<Renamed>,
}

pub(super) fn unreadable(what: &str, why: impl fmt::Display) -> TournamentError {
    TournamentError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

pub(super) fn moment(written: &str) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_str(written).map_err(|why| unreadable("the moment", why.code()))
}

pub(super) fn account(written: &str) -> Result<AccountId, TournamentError> {
    AccountId::from_str(written).map_err(|why| unreadable("the account", why.code()))
}

impl TournamentState {
    // What an event of creating or updating says, made into what a tournament is, all of it
    // read before any of it changes the tournament.
    pub(super) fn settle_from(
        website: Website,
        written: &Written,
    ) -> Result<Settled, TournamentError> {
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
        let address = TournamentAddress::from_str(&written.address)
            .map_err(|why| unreadable("the address", why.code()))?;
        Ok(Settled {
            website,
            name: TournamentName::new(&written.name).map_err(|why| unreadable("the name", why))?,
            starts: moment(&written.starts)?,
            finishes: moment(&written.finishes)?,
            format: TournamentFormat::from_str(&written.format)
                .map_err(|why| unreadable("the format", why))?,
            sport: Sport::from_str(&written.sport).map_err(|why| unreadable("the sport", why))?,
            country: country.clone(),
            region,
            subtitle: match &written.subtitle {
                None => None,
                Some(text) => {
                    TournamentSubtitle::new(text).map_err(|why| unreadable("the subtitle", why))?
                }
            },
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address,
        })
    }

    // The player an event names by the words it has them in, so that a name that is no id's
    // is a player there is not.
    pub(super) fn player_written(&self, written: &str) -> Option<&TournamentPlayer> {
        self.players
            .iter()
            .find(|player| player.id().value() == written)
    }

    pub(super) fn player_becomes(&mut self, player: TournamentPlayer) {
        if let Some(had) = self.players.iter_mut().find(|had| had.id() == player.id()) {
            *had = player;
        }
    }

    // The competition an event names by the words it has it in.
    pub(super) fn competition_written(&self, written: &str) -> Option<&CompetitionInTournament> {
        self.competitions
            .iter()
            .find(|competition| competition.reference.id().value() == written)
    }

    // The reference an event of adding a competition makes.
    pub(super) fn reference_of(
        id: &str,
        name: &str,
        slug: &str,
        order: &Number,
    ) -> Result<CompetitionReference, TournamentError> {
        let id = competition_id(id)?;
        CompetitionReference::new(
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
    pub(super) fn rules_of(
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

    pub(super) fn competition_added(&mut self, competition: CompetitionInTournament) {
        // Adding under an id the tournament has replaces that competition where it stands,
        // rather than adding another.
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
    pub(super) fn competition_updated(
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

    pub(super) fn competition_has(&mut self, reference: CompetitionReference) {
        if let Some(had) = self
            .competitions
            .iter_mut()
            .find(|had| had.reference.id() == reference.id())
        {
            had.reference = reference;
        }
    }

    pub(super) fn team_written(&self, written: &str) -> Option<&Team> {
        self.teams.iter().find(|team| team.id().value() == written)
    }

    pub(super) fn team_becomes(&mut self, team: Team) {
        if let Some(had) = self.teams.iter_mut().find(|had| had.id() == team.id()) {
            *had = team;
        }
    }

    // The player `player` of the team `team`, changed by `becoming` where both are there. Where
    // the team or the player is not, nothing is read or changed.
    pub(super) fn team_player_becomes(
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

    // Made from the teams rather than kept, so that a team's rename reaches its tests.
    pub(super) fn test_name(
        &self,
        first: &str,
        second: &str,
    ) -> Result<CompetitionName, TournamentError> {
        let (Some(first), Some(second)) = (self.team_written(first), self.team_written(second))
        else {
            return Err(TournamentError::NoSuchTeam);
        };
        CompetitionName::new(&format!("{} v {}", first.short_name(), second.short_name()))
            .map_err(|why| unreadable("the test's name", why.code().as_str()))
    }

    // A team given another short name gives every test it is in another name with it, and keeps
    // each test's slug, as a competition renamed does. An archived test is left as it is: the
    // number archiving gave it is what keeps its old name free, and renaming it would take that
    // back.
    pub(super) fn rename_tests_of(&mut self, written: &str) -> Result<(), TournamentError> {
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

    pub(super) fn become_settled(&mut self, settled: Settled) {
        if !self.addresses.contains(&settled.address) {
            self.addresses.push(settled.address.clone());
        }
        self.settled = Some(settled);
    }
}

// The events a tournament applies, a part to each thing they change. Each part passes over every
// event but its own, so an event is applied by one part only, and `apply` stays a list of them.

impl State for TournamentState {
    type Event = Event;
    type Kind = TournamentKind;
    type Error = TournamentError;

    /// How `event` changes this, as [`State::apply`] says.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts, the images
    /// there are make flags, the tables of names and regions make countries, the data for English
    /// collation is compiled in, and the patterns text is cleaned of are patterns.
    fn apply(&mut self, event: &Event) -> Result<(), TournamentError> {
        // Read all of what an event says before any of it changes the tournament, so that an
        // event that cannot be applied leaves it as it was. What a tournament holds besides, and
        // what is done to it, comes with the teams; any other kind of event is passed over
        // without a word.
        self.apply_to_the_tournament(event)?;
        self.apply_to_its_players(event)?;
        self.apply_to_competitions_added(event)?;
        self.apply_to_competitions_updated(event)?;
        self.apply_to_competitions_made(event)?;
        self.apply_to_its_tests(event)?;
        self.apply_to_the_order_of_competitions(event)?;
        self.apply_to_its_teams(event)?;
        self.apply_to_its_team_players(event)?;
        Ok(())
    }
}
