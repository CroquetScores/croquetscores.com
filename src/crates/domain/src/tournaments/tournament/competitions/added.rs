//! A tournament's competitions, as `tournament/competitions.rs` keeps them: a block, a knockout, a
//! losers knockout and a Swiss added.

use super::super::Tournament;
use super::super::competition_in_tournament::CompetitionRulesSaid;
use super::super::competition_in_tournament::CompetitionShape;
use super::super::error::TournamentError;
use super::super::state::maximum_hoops_written;
use crate::accounts::asker::Asker;
use crate::events::{BlockAdded, Event, KnockoutAdded, Number, SwissAdded};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::tie_break::TieBreak;

impl Tournament {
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
}
