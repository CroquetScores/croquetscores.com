//! What a tournament is, as what has happened to it leaves it: how each recorded event is applied,
//! and the readings of each kind of event that the tournament makes of it.

use std::fmt;
use std::str::FromStr;

use unicode_normalization::UnicodeNormalization;

use super::competition_in_tournament::CompetitionInTournament;
use super::competition_in_tournament::CompetitionRules;
use super::competition_in_tournament::CompetitionShape;
use super::competition_in_tournament::LosersOf;
use super::competition_reference::CompetitionReference;
use super::competition_reference::CompetitionReferenceDetails;
use super::details::TournamentDetails;
use super::error::TournamentError;
use super::id::TournamentId;
use super::id::TournamentKind;
use super::world_ranking_renames::Renamed;
use crate::accounts::account::AccountId;
use crate::accounts::asker::Asker;
use crate::accounts::value_objects::person_name::PersonName;
use crate::aggregate_root::State;
use crate::events::{
    Event, Maybe, Number, TeamPlayerUpdatedV2, TournamentCreated, TournamentUpdated,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::unicode::case::lowercase;
use crate::text::{Slug, trim};
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::free_slugs::slugs_for;
use crate::tournaments::orders::ORDER_STEP;
use crate::tournaments::team::{Team, TeamDetails, TeamId};
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use crate::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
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
use crate::tournaments::value_objects::tournament_address::TournamentAddress;
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_formats::formats_offered;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use crate::tournaments::value_objects::website::Website;
use crate::tournaments::value_objects::world_ranking_name::WorldRankingName;
use crate::validation::Code;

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
impl TournamentState {
    fn apply_to_the_tournament(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentCreated(created) => {
                let website = Website::from_str(&created.website)
                    .map_err(|why| unreadable("the website", why.code()))?;
                let settled = Self::settle_from(website, &written_by(created))?;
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
                let settled = Self::settle_from(website, &written_by_update(updated))?;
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
                // taken off nothing.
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
            _ => {}
        }
        Ok(())
    }

    // Either version of an update, which differ only in whether an account caused it.
    fn apply_a_player_updated(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentPlayerUpdated(updated) => {
                moment(&updated.occurred_at)?;
                // What is kept of a player the tournament does not have is passed over unread.
                if let Some(had) = self.player_written(&updated.player_id) {
                    let player = had
                        .update(&TournamentPlayerDetails {
                            name: &updated.name,
                            representing: updated.representing.as_deref(),
                            handicap: updated.handicap.as_deref(),
                            flag: updated.flag.as_deref(),
                            world_ranking_name: updated.world_ranking_name.as_deref(),
                            world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                        })
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerUpdatedV2(updated) => {
                // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
                let at = moment(&updated.occurred_at)?;
                // What is kept of a player the tournament does not have is passed over unread.
                if let Some(had) = self.player_written(&updated.player_id) {
                    let from = known_by(had.world_ranking_name(), had.name());
                    let details = TournamentPlayerDetails {
                        name: &updated.name,
                        representing: updated.representing.as_deref(),
                        handicap: updated.handicap.as_deref(),
                        flag: updated.flag.as_deref(),
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    };
                    // Nobody caused it, so the site followed the rankings, which it does for an
                    // archived player too, and leaves them archived.
                    let player = if updated.created_by.is_none() {
                        had.following_the_rankings(&details)
                    } else {
                        had.update(&details)
                    }
                    .map_err(|why| unreadable("the player", why.code()))?;
                    // A manager's update is written in the same kind, with their account, so only
                    // one no account caused is the site following the rankings.
                    if updated.created_by.is_none() {
                        self.renames.push(Renamed {
                            team: None,
                            player: updated.player_id.clone(),
                            from,
                            to: known_by(player.world_ranking_name(), player.name()),
                            at,
                        });
                    }
                    self.player_becomes(player);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_its_players(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentPlayerAdded(added) => {
                let id = TournamentPlayerId::from_str(&added.player_id)
                    .map_err(|why| unreadable("the player", why.code()))?;
                let slug = Slug::from_str(&added.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let player = TournamentPlayer::new(
                    id,
                    &TournamentPlayerDetails {
                        name: &added.name,
                        representing: added.representing.as_deref(),
                        handicap: added.handicap.as_deref(),
                        flag: added.flag.as_deref(),
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                    slug,
                    written_number(&added.order),
                )
                .map_err(|why| unreadable("the player", why.code()))?;
                moment(&added.occurred_at)?;
                // Adding under an id the tournament has replaces that player where they stand,
                // rather than adding another.
                match self.players.iter_mut().find(|had| had.id() == player.id()) {
                    Some(had) => *had = player,
                    None => self.players.push(player),
                }
            }
            Event::TournamentPlayerUpdated(_) | Event::TournamentPlayerUpdatedV2(_) => {
                self.apply_a_player_updated(event)?;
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
            Event::TournamentPlayerAnonymised(anonymised) => {
                moment(&anonymised.occurred_at)?;
                if let Some(had) = self.player_written(&anonymised.player_id) {
                    let player = match &anonymised.name {
                        None => had.anonymise(),
                        Some(name) => had
                            .anonymise_as(name)
                            .map_err(|why| unreadable("the anonymised name", why))?,
                    };
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    if let Some(had) = self.player_written(written) {
                        #[expect(
                            clippy::cast_possible_wrap,
                            clippy::cast_precision_loss,
                            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                        )]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let player = had
                            .with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))?;
                        self.player_becomes(player);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_competitions_added(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::BlockAdded(added) => {
                let reference = Self::reference_of(
                    &added.competition_id,
                    &added.name,
                    &added.slug,
                    &added.order,
                )?;
                let shape = CompetitionShape::Block {
                    best_of: best_of_of(&added.best_of)?,
                    rounds: Rounds::new(written_number(&added.rounds))
                        .map_err(|why| unreadable("the rounds", why))?,
                    tie_break: TieBreak::from_str(&added.tie_break)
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
                let reference = Self::reference_of(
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
                let reference = Self::reference_of(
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
            // tournament has the competition; only its name is passed over with the rest of an
            // update of one it does not have.
            _ => {}
        }
        Ok(())
    }

    fn apply_to_competitions_updated(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::BlockUpdated(updated) => {
                let shape = CompetitionShape::Block {
                    best_of: best_of_of(&updated.best_of)?,
                    rounds: Rounds::new(written_number(&updated.rounds))
                        .map_err(|why| unreadable("the rounds", why))?,
                    tie_break: TieBreak::from_str(&updated.tie_break)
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
            _ => {}
        }
        Ok(())
    }

    fn apply_to_competitions_made(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            // A change of kind is applied as an update is, with the shape of the kind it was made.
            // A knockout made of a block or a Swiss takes nobody's losers, since only adding one
            // as a losers knockout makes it one.
            Event::CompetitionMadeBlock(made) => {
                let shape = CompetitionShape::Block {
                    best_of: best_of_of(&made.best_of)?,
                    rounds: Rounds::new(written_number(&made.rounds))
                        .map_err(|why| unreadable("the rounds", why))?,
                    tie_break: TieBreak::from_str(&made.tie_break)
                        .map_err(|why| unreadable("the tie break", why))?,
                };
                let rules = self.rules_of(
                    (made.handicap, made.draws_allowed, made.world_rankings),
                    &made.maximum_hoops,
                    Some(made.advantage),
                )?;
                moment(&made.occurred_at)?;
                self.competition_updated(&made.competition_id, &made.name, shape, rules)?;
            }
            Event::CompetitionMadeKnockout(made) => {
                let shape = CompetitionShape::Knockout {
                    draw: draw_of(&made.places, &made.rounds)?,
                    losers_of: None,
                };
                let rules = self.rules_of(
                    (made.handicap, made.draws_allowed, made.world_rankings),
                    &made.maximum_hoops,
                    Some(made.advantage),
                )?;
                moment(&made.occurred_at)?;
                self.competition_updated(&made.competition_id, &made.name, shape, rules)?;
            }
            Event::CompetitionMadeSwiss(made) => {
                let shape = CompetitionShape::Swiss {
                    best_of: best_of_of(&made.best_of)?,
                };
                let rules = self.rules_of(
                    (made.handicap, made.draws_allowed, made.world_rankings),
                    &made.maximum_hoops,
                    Some(made.advantage),
                )?;
                moment(&made.occurred_at)?;
                self.competition_updated(&made.competition_id, &made.name, shape, rules)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_its_tests(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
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
                let reference = Self::reference_of(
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
            _ => {}
        }
        Ok(())
    }

    fn apply_to_the_order_of_competitions(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::CompetitionArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(found) = self.competition_written(&archived.competition_id) {
                    // Each change is made, one at a time, and each asks the reference to be
                    // what a reference is.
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
                        #[expect(
                            clippy::cast_possible_wrap,
                            clippy::cast_precision_loss,
                            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                        )]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let reference = reference_with(&found.reference, None, None, Some(order))?;
                        self.competition_has(reference);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_its_teams(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TeamAdded(added) => {
                let id = TeamId::from_str(&added.team_id)
                    .map_err(|why| unreadable("the team", why.code()))?;
                let slug = Slug::from_str(&added.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let team = Team::new(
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
                // Adding under an id the tournament has replaces that team where it stands.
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
                        #[expect(
                            clippy::cast_possible_wrap,
                            clippy::cast_precision_loss,
                            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                        )]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let team = had
                            .with_order(order)
                            .map_err(|why| unreadable("the team", why.code()))?;
                        self.team_becomes(team);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    // The second version of a team player's update, whoever caused it, and kept as a rename where
    // nobody did. Apart from the other kinds, so that `apply_to_its_team_players` stays short.
    fn apply_a_team_player_updated(
        &mut self,
        updated: &TeamPlayerUpdatedV2,
    ) -> Result<(), TournamentError> {
        // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
        let at = moment(&updated.occurred_at)?;
        let known = |state: &Self| {
            state
                .team_written(&updated.team_id)
                .and_then(|team| team.player_written(&updated.player_id))
                .map(|player| known_by(player.world_ranking_name(), player.name()))
        };
        let from = known(self);
        self.team_player_becomes(&updated.team_id, &updated.player_id, |had| {
            let details = TeamPlayerDetails {
                name: &updated.name,
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            };
            // Nobody caused it, so the site followed the rankings, which it does for an archived
            // player too, and leaves them archived.
            if updated.created_by.is_none() {
                had.following_the_rankings(&details)
            } else {
                had.update(&details)
            }
            .map_err(|why| unreadable("the player", why.code()))
        })?;
        // Only one no account caused, as in `apply_a_player_updated`. What is kept of
        // a player the tournament does not have was passed over, and is not told either.
        if let (None, Some(from), Some(to)) = (&updated.created_by, from, known(self)) {
            self.renames.push(Renamed {
                team: Some(updated.team_id.clone()),
                player: updated.player_id.clone(),
                from,
                to,
                at,
            });
        }
        Ok(())
    }

    fn apply_to_its_team_players(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            // What is kept of a player of a team the tournament does not have is passed over
            // without being read: only a team that is there is asked what its player is.
            Event::TeamPlayerAdded(added) => {
                moment(&added.occurred_at)?;
                if let Some(had) = self.team_written(&added.team_id) {
                    let id = TeamPlayerId::from_str(&added.player_id)
                        .map_err(|why| unreadable("the player", why.code()))?;
                    let slug = Slug::from_str(&added.slug)
                        .map_err(|why| unreadable("the slug", why.code()))?;
                    let player = TeamPlayer::new(
                        id,
                        &TeamPlayerDetails {
                            name: &added.name,
                            world_ranking_name: added.world_ranking_name.as_deref(),
                            world_ranking_player_id: added.world_ranking_player_id.as_deref(),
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
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    })
                    .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerUpdatedV2(updated) => self.apply_a_team_player_updated(updated)?,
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
            Event::TeamPlayerAnonymised(anonymised) => {
                moment(&anonymised.occurred_at)?;
                self.team_player_becomes(&anonymised.team_id, &anonymised.player_id, |had| {
                    Ok(had.anonymise())
                })?;
            }
            Event::TeamPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    #[expect(
                        clippy::cast_possible_wrap,
                        clippy::cast_precision_loss,
                        reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                    )]
                    let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                    self.team_player_becomes(&spaced.team_id, written, |had| {
                        had.with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))
                    })?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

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

pub(super) fn competition_id(written: &str) -> Result<CompetitionId, TournamentError> {
    CompetitionId::from_str(written).map_err(|why| unreadable("the competition", why.code()))
}

pub(super) fn best_of_of(written: &Number) -> Result<BestOf, TournamentError> {
    BestOf::new(written_number(written)).map_err(|why| unreadable("the best of", why))
}

pub(super) fn draw_of(places: &Number, rounds: &[Number]) -> Result<KnockoutDraw, TournamentError> {
    let rounds: Vec<f64> = rounds.iter().map(written_number).collect();
    KnockoutDraw::new(written_number(places), &rounds)
        .map_err(|why| unreadable("the draw", why.code()))
}

// A reference as it was, with what it says changed: made again, so that it is asked what a
// reference is asked.
pub(super) fn reference_with(
    reference: &CompetitionReference,
    name: Option<&str>,
    archived: Option<bool>,
    order: Option<f64>,
) -> Result<CompetitionReference, TournamentError> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "an order is a whole number below 2^53, so it is held exactly"
    )]
    let was = reference.order() as f64;
    CompetitionReference::new(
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
pub(super) enum Kind {
    Block,
    Knockout,
    Swiss,
    Test,
}

impl Kind {
    pub(super) fn of(shape: &CompetitionShape) -> Self {
        match shape {
            CompetitionShape::Block { .. } => Self::Block,
            CompetitionShape::Knockout { .. } => Self::Knockout,
            CompetitionShape::Swiss { .. } => Self::Swiss,
            CompetitionShape::Test { .. } => Self::Test,
        }
    }

    pub(super) fn not_a(self) -> TournamentError {
        match self {
            Self::Block => TournamentError::NotABlock,
            Self::Knockout => TournamentError::NotAKnockout,
            Self::Swiss => TournamentError::NotASwiss,
            Self::Test => TournamentError::NotATest,
        }
    }
}

pub(super) fn test_shape_of(
    first_team: &str,
    second_team: &str,
    starts: &str,
    finishes: &str,
    expected_matches: &Number,
    best_of: &Number,
    group: Option<&str>,
) -> Result<CompetitionShape, TournamentError> {
    Ok(CompetitionShape::Test {
        first_team: TeamId::from_str(first_team)
            .map_err(|why| unreadable("the team", why.code()))?,
        second_team: TeamId::from_str(second_team)
            .map_err(|why| unreadable("the team", why.code()))?,
        starts: day_written(starts)?,
        finishes: day_written(finishes)?,
        expected_matches: ExpectedMatches::new(written_number(expected_matches))
            .map_err(|why| unreadable("the expected matches", why))?,
        best_of: best_of_of(best_of)?,
        group: match group {
            Some(written) => {
                TestGroup::new(written).map_err(|why| unreadable("the test's group", why))?
            }
            None => None,
        },
    })
}

// Whole days are held as midnight in UTC, the only form a moment is read in, so that two days
// compare as the days they are.
pub(super) fn day_written(written: &str) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_str(&format!("{written}T00:00:00.000Z"))
        .map_err(|why| unreadable("the day", why.code()))
}

// The day as the string an event keeps it as. A moment is always written in UTC, so the day is
// the UTC one, and the strings compare in day order.
pub(super) fn day_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// A number of hoops as an event writes it: a whole number as one, and nothing as nothing.
pub(super) fn maximum_hoops_written(most: Option<f64>) -> Maybe<Number> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "only a whole number below 9e15 is cast, which an i64 holds exactly"
    )]
    match most {
        None => Maybe::Null,
        Some(most) if most.fract() == 0.0 && most.abs() < 9.0e15 => {
            Maybe::Value(Number::from(most as i64))
        }
        Some(most) => Number::from_f64(most).map_or(Maybe::Null, Maybe::Value),
    }
}

// A number as it was kept, read as the number it is.
pub(super) fn written_number(number: &Number) -> f64 {
    number.as_f64().unwrap_or(f64::NAN)
}

// A name is the same name however it is capitalised and however its accents were typed, as a
// reader takes it.
pub(super) fn same_name(one: &str, other: &str) -> bool {
    lowercase(one).nfc().eq(lowercase(other).nfc())
}

// The name the rankings know a player by: their world ranking name, or their name where they have
// none, as `known_in_the_rankings` gives every player added or updated now one. Only a player kept
// before that has none.
fn known_by(world_ranking_name: Option<&WorldRankingName>, name: &PersonName) -> String {
    world_ranking_name.map_or_else(|| name.to_string(), ToString::to_string)
}

// Whatever a player is added with or updated to, they have a world ranking name, since it is
// what the public site knows a player by from one tournament to the next: the one given, or
// their name where none was, in every sport.
pub(super) fn known_in_the_rankings<'a>(
    details: &TournamentPlayerDetails<'a>,
) -> TournamentPlayerDetails<'a> {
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
pub(super) fn known_in_the_rankings_of_team<'a>(
    details: &TeamPlayerDetails<'a>,
) -> TeamPlayerDetails<'a> {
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

// Whether two players of a team are known in the rankings the same way: by one world ranking name,
// tied to one world ranking player.
pub(super) fn same_in_the_rankings(one: &TeamPlayer, other: &TeamPlayer) -> bool {
    one.world_ranking_name().map(ToString::to_string)
        == other.world_ranking_name().map(ToString::to_string)
        && one.world_ranking_player_id() == other.world_ranking_player_id()
}

// What a player is, as an event of them writes it, so that two players are the same when
// every one of these is, and an update that changes nothing records nothing.
pub(super) fn same_player(one: &TournamentPlayer, other: &TournamentPlayer) -> bool {
    one.name() == other.name()
        && one.representing() == other.representing()
        && one.handicap() == other.handicap()
        && one.flag().map(ToString::to_string) == other.flag().map(ToString::to_string)
        && one.world_ranking_name() == other.world_ranking_name()
        && one.world_ranking_player_id() == other.world_ranking_player_id()
}

pub(super) fn add_once(accounts: &mut Vec<AccountId>, account: AccountId) {
    if !accounts.contains(&account) {
        accounts.push(account);
    }
}

pub(super) fn written_by(created: &TournamentCreated) -> Written {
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

pub(super) fn written_by_update(updated: &TournamentUpdated) -> Written {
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
pub(super) fn level_tests_drawn_for(
    format: TournamentFormat,
    said: Option<bool>,
) -> Result<bool, TournamentError> {
    if said == Some(true) && !format.is_team_format() {
        return Err(TournamentError::DrawnTestsWithoutTeams);
    }
    Ok(said.unwrap_or_else(|| format.draws_level_tests()))
}

// The moment the year begins, in milliseconds since the start of 1970. JavaScript's
// `Date.UTC(year, 0, 1)` reads a year from 0 to 99 as one of the twentieth century, which is
// not reproduced: the year it is asked of is the year of a clock, and no clock says one.
pub(super) fn start_of_year(year: i64) -> i64 {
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
// the year and the sport it is in. One `brought_over` by the import keeps the finish it was
// given.
pub(super) fn settle(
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
pub(super) fn address_for(
    id: &TournamentId,
    current: Option<&TournamentAddress>,
    name: &TournamentName,
    year: i64,
    sport: Sport,
    taken: &dyn Fn(&TournamentAddress) -> bool,
) -> Result<TournamentAddress, TournamentError> {
    if let Some(current) = current
        && i64::from(current.year()) == year
        && current.sport() == sport
    {
        return Ok(current.clone());
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a year is far below 2^53, so it is held exactly"
    )]
    let year = year as f64;
    let slug = Slug::from_name(name.as_str()).expect("a name is one a slug can be made of");
    let mut last = None;
    for candidate in slugs_for(&slug, id) {
        let address =
            TournamentAddress::new(year, sport, candidate).map_err(TournamentError::Address)?;
        if !taken(&address) {
            return Ok(address);
        }
        last = Some(address);
    }
    // The last slug has the tournament id's own characters, which nobody else can have, so it
    // is the tournament's whatever `taken` says of it.
    Ok(last.expect("the slugs a thing may be found at end with its own characters"))
}

pub(super) fn creation(settled: &Settled, by: &Asker, at: ReadOnlyDate) -> TournamentCreated {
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
