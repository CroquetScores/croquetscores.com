//! A tournament's competitions, added, updated, moved and archived, and the rules each is given.

// Each kind of change to the competitions in a module of its own, beside what they all find and
// refuse here.
mod added;
mod archived_and_moved;
mod of_tests;
mod updated;

use super::Tournament;
use super::competition_in_tournament::CompetitionInTournament;
use super::competition_in_tournament::CompetitionRules;
use super::competition_in_tournament::CompetitionRulesSaid;
use super::competition_in_tournament::TestDetails;
use super::error::TournamentError;
use super::state::Kind;
use super::state::day_of;
use super::state::same_name;
use crate::events::Maybe;
use crate::text::Slug;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::orders::order_after;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::sport::Sport;

impl Tournament {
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
    pub(super) fn competitions_by_order(&self) -> Vec<&CompetitionInTournament> {
        let mut competitions: Vec<&CompetitionInTournament> =
            self.state().competitions.iter().collect();
        competitions.sort_by_key(|competition| competition.reference.order());
        competitions
    }

    // A step more than the highest order there is, for a competition put last: one added, or one
    // archived. Archived competitions still count, so that no order is ever given twice.
    pub(super) fn next_competition_order(&self) -> i64 {
        order_after(
            self.state()
                .competitions
                .iter()
                .map(|competition| competition.reference.order()),
        )
    }

    pub(super) fn competition_found(
        &self,
        id: &CompetitionId,
    ) -> Result<&CompetitionInTournament, TournamentError> {
        self.state()
            .competitions
            .iter()
            .find(|competition| competition.reference.id() == id)
            .ok_or(TournamentError::NoSuchCompetition)
    }

    pub(super) fn refuse_a_competition_name_taken(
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
    pub(super) fn place_for(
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
    pub(super) fn rules_for(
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

    // What the rules of `found` are once it is updated and `said` is what the update says of them.
    // Where the update says no rules at all, they are as they were. Where it says any, every rule
    // is settled as adding a competition settles it, so one the update leaves unsaid takes its
    // default, not the value it had:.
    //
    // Whether it is Advantage is not changed once the competition has a game kept, archived or
    // withdrawn included: a game of one is kept as a scoring fraction and a game of the other as
    // typed points, and neither can be read as the other. A change to nothing else is not
    // refused for it.
    pub(super) fn rules_to_update(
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
    pub(super) fn competition_to_update(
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
    pub(super) fn test_place(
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
    pub(super) fn refuse_unless_a_test_can_be(
        &self,
        details: &TestDetails<'_>,
        had: Option<(&str, &str)>,
    ) -> Result<(), TournamentError> {
        if details.first_team == details.second_team {
            return Err(TournamentError::TestAgainstItself);
        }
        // Both teams are found before either is asked whether it is in use, so a test with a team
        // the tournament does not have is refused as that, first.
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
}
