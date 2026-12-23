//! What a tournament is, as `tournament/state.rs` applies what has happened to it: the events of its
//! competitions and tests, added, updated, made and put in order, and the readings of what they
//! say.

use std::str::FromStr;

use super::super::competition_in_tournament::CompetitionInTournament;
use super::super::competition_in_tournament::CompetitionShape;
use super::super::competition_in_tournament::LosersOf;
use super::super::competition_reference::CompetitionReference;
use super::super::competition_reference::CompetitionReferenceDetails;
use super::super::error::TournamentError;
use crate::events::{Event, Maybe, Number};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::orders::ORDER_STEP;
use crate::tournaments::team::TeamId;
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::expected_matches::ExpectedMatches;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::test_group::TestGroup;
use crate::tournaments::value_objects::tie_break::TieBreak;

use super::{TournamentState, moment, unreadable};

pub(in crate::tournaments::tournament) fn competition_id(
    written: &str,
) -> Result<CompetitionId, TournamentError> {
    CompetitionId::from_str(written).map_err(|why| unreadable("the competition", why.code()))
}

pub(in crate::tournaments::tournament) fn best_of_of(
    written: &Number,
) -> Result<BestOf, TournamentError> {
    BestOf::new(written_number(written)).map_err(|why| unreadable("the best of", why))
}

pub(in crate::tournaments::tournament) fn draw_of(
    places: &Number,
    rounds: &[Number],
) -> Result<KnockoutDraw, TournamentError> {
    let rounds: Vec<f64> = rounds.iter().map(written_number).collect();
    KnockoutDraw::new(written_number(places), &rounds)
        .map_err(|why| unreadable("the draw", why.code()))
}

// A reference as it was, with what it says changed: made again, so that it is asked what a
// reference is asked.
pub(in crate::tournaments::tournament) fn reference_with(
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
pub(in crate::tournaments::tournament) enum Kind {
    Block,
    Knockout,
    Swiss,
    Test,
}

impl Kind {
    pub(in crate::tournaments::tournament) fn of(shape: &CompetitionShape) -> Self {
        match shape {
            CompetitionShape::Block { .. } => Self::Block,
            CompetitionShape::Knockout { .. } => Self::Knockout,
            CompetitionShape::Swiss { .. } => Self::Swiss,
            CompetitionShape::Test { .. } => Self::Test,
        }
    }

    pub(in crate::tournaments::tournament) fn not_a(self) -> TournamentError {
        match self {
            Self::Block => TournamentError::NotABlock,
            Self::Knockout => TournamentError::NotAKnockout,
            Self::Swiss => TournamentError::NotASwiss,
            Self::Test => TournamentError::NotATest,
        }
    }
}

pub(in crate::tournaments::tournament) fn test_shape_of(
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
pub(in crate::tournaments::tournament) fn day_written(
    written: &str,
) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_str(&format!("{written}T00:00:00.000Z"))
        .map_err(|why| unreadable("the day", why.code()))
}

// The day as the string an event keeps it as. A moment is always written in UTC, so the day is
// the UTC one, and the strings compare in day order.
pub(in crate::tournaments::tournament) fn day_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// A number of hoops as an event writes it: a whole number as one, and nothing as nothing.
pub(in crate::tournaments::tournament) fn maximum_hoops_written(
    most: Option<f64>,
) -> Maybe<Number> {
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
pub(in crate::tournaments::tournament) fn written_number(number: &Number) -> f64 {
    number.as_f64().unwrap_or(f64::NAN)
}

impl TournamentState {
    pub(super) fn apply_to_competitions_added(
        &mut self,
        event: &Event,
    ) -> Result<(), TournamentError> {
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

    pub(super) fn apply_to_competitions_updated(
        &mut self,
        event: &Event,
    ) -> Result<(), TournamentError> {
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

    pub(super) fn apply_to_competitions_made(
        &mut self,
        event: &Event,
    ) -> Result<(), TournamentError> {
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

    pub(super) fn apply_to_its_tests(&mut self, event: &Event) -> Result<(), TournamentError> {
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

    pub(super) fn apply_to_the_order_of_competitions(
        &mut self,
        event: &Event,
    ) -> Result<(), TournamentError> {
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
}
