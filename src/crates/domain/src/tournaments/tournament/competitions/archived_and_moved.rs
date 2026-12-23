//! A tournament's competitions, as `tournament/competitions.rs` keeps them: a competition
//! archived, restored and moved among the others.

use super::super::Tournament;
use super::super::competition_in_tournament::CompetitionInTournament;
use super::super::competition_in_tournament::CompetitionShape;
use super::super::competition_in_tournament::TestPlayed;
use super::super::error::TournamentError;
use super::super::state::same_name;
use crate::accounts::asker::Asker;
use crate::events::{
    CompetitionArchived, CompetitionMoved, CompetitionRestored, CompetitionsSpacedOut, Event,
    Number,
};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::orders::{Direction, Moving, NoSuchPlace, order_past, passing};
use crate::tournaments::value_objects::competition_name::CompetitionName;

impl Tournament {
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
