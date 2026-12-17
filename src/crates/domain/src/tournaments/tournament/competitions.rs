//! A tournament's competitions, added, updated, moved and archived, and the rules each is given.

use super::Tournament;
use super::competition_in_tournament::CompetitionInTournament;
use super::competition_in_tournament::CompetitionRules;
use super::competition_in_tournament::CompetitionRulesSaid;
use super::competition_in_tournament::CompetitionShape;
use super::competition_in_tournament::KindToMake;
use super::competition_in_tournament::KnockoutRoundsPlayed;
use super::competition_in_tournament::TestDetails;
use super::competition_in_tournament::TestPlayed;
use super::error::TournamentError;
use super::state::Kind;
use super::state::day_of;
use super::state::maximum_hoops_written;
use super::state::same_name;
use crate::accounts::asker::Asker;
use crate::events::{
    BlockAdded, BlockUpdated, CompetitionArchived, CompetitionMadeBlock, CompetitionMadeKnockout,
    CompetitionMadeSwiss, CompetitionMoved, CompetitionRestored, CompetitionsSpacedOut, Event,
    KnockoutAdded, KnockoutUpdated, Maybe, Number, SwissAdded, SwissUpdated, TestAdded,
    TestUpdated,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::orders::{
    Direction, Moving, NoSuchPlace, order_after, order_past, passing,
};
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::tie_break::TieBreak;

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
    /// Never in practice: a name that passes makes a slug, `slugs_for` always has a last, a
    /// tournament is made by creating it or rebuilt from a stream that did, and what is recorded is
    /// what a tournament can apply. Nor where `order_after` does, and it says why it does not.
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
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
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
    /// Never in practice: `slugs_for` always has a last, a tournament is made by creating it or
    /// rebuilt from a stream that did, and what is recorded is what a tournament can apply. Nor
    /// where `order_after` does, and it says why it does not.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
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
    /// Never in practice: see `add_block`. Nor where `order_after` does, and it says why it does
    /// not.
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
    /// takes its default rather than its source's value: a handicap knockout's losers play
    /// with handicaps only where the rules say so.
    ///
    /// # Errors
    ///
    /// As `add_block`, and `Tournament.NoSuchCompetition`, `Tournament.NotAKnockout`,
    /// `Tournament.CompetitionArchived` and `Tournament.NoSuchRound` for what it takes losers
    /// from.
    ///
    /// # Panics
    ///
    /// Never in practice: see `add_block`. Nor where `order_after` does, and it says why it does
    /// not.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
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
        // The round is a whole number of the knockout's rounds before its last, so a fraction
        // is no round at all rather than being cut to one.
        let last = draw.rounds().len().saturating_sub(1);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a draw has few rounds, so their count is held exactly"
        )]
        if round.fract() != 0.0 || round < 0.0 || round >= last as f64 {
            return Err(TournamentError::NoSuchRound);
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the round is a whole number from 0 below the draw's rounds, so it fits"
        )]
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
    /// Never in practice: see `add_block`. Nor where `order_after` does, and it says why it does
    /// not.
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
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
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
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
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
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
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

    /// That the block, knockout or Swiss `id` is now called `name` and is the kind `to` says, with
    /// the shape it says. It keeps its id, its slug, its order and whether it is archived, so its
    /// address still finds it. How it is played and counted is said as an update says it.
    ///
    /// A change of kind is asked for as such, and not as an update, so that an update of the
    /// wrong kind is still refused rather than taken as a change. Its players and its games are
    /// the competition's to keep, and only the tournament says what kind they are read as, so a
    /// competition with a game kept, archived and withdrawn ones included, keeps its kind:
    /// a game played as a block's match cannot be read, or restored, as a knockout's. Whether it
    /// has one is not the tournament's to know, so whatever asks says.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once archived,
    /// `Tournament.NoSuchCompetition`, `Tournament.NotABlockKnockoutOrSwiss` for a test,
    /// `Tournament.CompetitionArchived`, `Tournament.CompetitionAlreadyThatKind` where it is
    /// already the kind asked for, `Tournament.LosersKnockoutKindFixed` for a losers knockout,
    /// `Tournament.KnockoutHasLosersKnockouts` for a knockout another takes losers from,
    /// archived or not, `Tournament.CompetitionHasGames`, `Tournament.CompetitionNameTaken`, and
    /// whatever its rules refuse.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
    pub fn change_competition_kind(
        &mut self,
        id: &CompetitionId,
        name: &CompetitionName,
        to: &KindToMake,
        has_games: bool,
        rules: Option<&CompetitionRulesSaid>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.competition_found(id)?;
        if matches!(found.shape, CompetitionShape::Test { .. }) {
            return Err(TournamentError::NotABlockKnockoutOrSwiss);
        }
        if found.reference.archived() {
            return Err(TournamentError::CompetitionArchived);
        }
        let asked = match to {
            KindToMake::Block { .. } => Kind::Block,
            KindToMake::Knockout { .. } => Kind::Knockout,
            KindToMake::Swiss { .. } => Kind::Swiss,
        };
        // Refused rather than taken as an update: an update of a knockout is asked whether it
        // moves a player who has games, and a change of kind is not, so taking one for the
        // other would let a draw be changed under games without being asked.
        if Kind::of(&found.shape) == asked {
            return Err(TournamentError::CompetitionAlreadyThatKind);
        }
        if matches!(
            found.shape,
            CompetitionShape::Knockout {
                losers_of: Some(_),
                ..
            }
        ) {
            return Err(TournamentError::LosersKnockoutKindFixed);
        }
        // Archived ones count as well: restoring one would leave it taking the losers of a block.
        if self.state().competitions.iter().any(|other| {
            matches!(&other.shape, CompetitionShape::Knockout { losers_of: Some(taking), .. }
                if taking.competition_id == *id)
        }) {
            return Err(TournamentError::KnockoutHasLosersKnockouts);
        }
        if has_games {
            return Err(TournamentError::CompetitionHasGames);
        }
        self.refuse_a_competition_name_taken(id, name)?;
        let settled = self.rules_to_update(found, rules, false)?;
        let (created_by, occurred_at) = (by.account().to_string(), at.to_iso_string());
        let (competition_id, name) = (id.to_string(), name.to_string());
        let maximum_hoops = maximum_hoops_written(settled.maximum_hoops);
        self.record(match to {
            KindToMake::Block {
                best_of,
                rounds,
                tie_break,
            } => Event::CompetitionMadeBlock(CompetitionMadeBlock {
                created_by,
                occurred_at,
                competition_id,
                name,
                best_of: Number::from(best_of.count()),
                rounds: Number::from(rounds.count()),
                handicap: settled.handicap,
                draws_allowed: settled.draws_allowed,
                world_rankings: settled.world_rankings,
                tie_break: tie_break.unwrap_or(TieBreak::UNLESS_TOLD).code().to_owned(),
                maximum_hoops,
                advantage: settled.advantage,
            }),
            KindToMake::Knockout { draw } => {
                Event::CompetitionMadeKnockout(CompetitionMadeKnockout {
                    created_by,
                    occurred_at,
                    competition_id,
                    name,
                    places: Number::from(draw.places()),
                    handicap: settled.handicap,
                    draws_allowed: settled.draws_allowed,
                    world_rankings: settled.world_rankings,
                    rounds: draw
                        .rounds()
                        .iter()
                        .map(|round| Number::from(round.count()))
                        .collect(),
                    maximum_hoops,
                    advantage: settled.advantage,
                })
            }
            KindToMake::Swiss { best_of } => Event::CompetitionMadeSwiss(CompetitionMadeSwiss {
                created_by,
                occurred_at,
                competition_id,
                name,
                best_of: Number::from(best_of.count()),
                handicap: settled.handicap,
                draws_allowed: settled.draws_allowed,
                world_rankings: settled.world_rankings,
                maximum_hoops,
                advantage: settled.advantage,
            }),
        });
        Ok(())
    }

    // What an archived competition called `name` is renamed to: the name with the first number
    // from 1 after it that no competition has, archived or not, so that a number is never given
    // twice. The first unused number and not one more than the highest, so that a number left
    // free by a competition that was renamed is used again.
    pub(super) fn name_freed_for(&self, name: &CompetitionName) -> String {
        let taken: Vec<String> = self
            .state()
            .competitions
            .iter()
            .map(|competition| competition.reference.name().to_string())
            .collect();
        // Bounded so that the search is seen to end: of the numbers up to one more than the
        // competitions there are, one is always free.
        (1..=u32::MAX)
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
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply, a slug made of a name is
    /// one that reading it back accepts, and a number not too large fits a name and one is always
    /// free. Nor where `order_after` does, and it says why it does not.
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
    /// Never in practice: once the competitions are spaced out there is room to move into, and what
    /// is recorded is what a tournament can apply. Nor where `order_past` does, and it says why it
    /// does not.
    pub fn move_competition(
        &mut self,
        id: &CompetitionId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.put_competition(id, Moving::Way(direction), by, at)
    }

    /// That the competition `id` is put in `place` among those not archived, the first being 1:
    /// just before the one there where that is higher up, just after it where it is lower down,
    /// given its order as a move up or down past that one would give it. The archived are not
    /// counted, since a list of the competitions in use does not show them. Putting a competition
    /// in the place it has records nothing.
    ///
    /// # Errors
    ///
    /// As `move_competition`, and `Tournament.NoSuchPlace` for a place the competitions in use do
    /// not have.
    ///
    /// # Panics
    ///
    /// Never in practice, as `move_competition` says.
    pub fn place_competition(
        &mut self,
        id: &CompetitionId,
        place: i64,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.put_competition(id, Moving::To(place), by, at)
    }

    // What moving a competition a place and putting it in one share: both put it past one of those
    // in use, which is where a move up or down and a place differ.
    fn put_competition(
        &mut self,
        id: &CompetitionId,
        moving: Moving,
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
        let Some((passed, direction)) = passing(place, in_use.len(), moving)
            .map_err(|NoSuchPlace| TournamentError::NoSuchPlace)?
        else {
            return Ok(());
        };
        let passed = in_use
            .get(passed)
            .map(|competition| competition.reference.id().clone())
            .expect("the place passed is one of those in use");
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
    /// archived: a test renamed by its team while archived keeps its old name. One that is not
    /// records nothing.
    ///
    /// # Errors
    ///
    /// As `archive_competition`, and `Tournament.LosersKnockoutSourceArchived` for a knockout
    /// whose losers come from one that is archived.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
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
}
