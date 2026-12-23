//! A tournament's competitions, as `tournament/competitions.rs` keeps them: a test added and
//! updated.

use super::super::Tournament;
use super::super::competition_in_tournament::CompetitionShape;
use super::super::competition_in_tournament::TestDetails;
use super::super::competition_in_tournament::TestPlayed;
use super::super::error::TournamentError;
use super::super::state::day_of;
use super::super::state::maximum_hoops_written;
use crate::accounts::asker::Asker;
use crate::events::{Event, Number, TestAdded, TestUpdated};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;

impl Tournament {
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
}
