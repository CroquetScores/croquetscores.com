//! A tournament's competitions, as `tournament/competitions.rs` keeps them: a block, a knockout and a
//! Swiss updated, and a competition made another kind.

use super::super::Tournament;
use super::super::competition_in_tournament::CompetitionRulesSaid;
use super::super::competition_in_tournament::CompetitionShape;
use super::super::competition_in_tournament::KindToMake;
use super::super::competition_in_tournament::KnockoutRoundsPlayed;
use super::super::error::TournamentError;
use super::super::state::Kind;
use super::super::state::maximum_hoops_written;
use crate::accounts::asker::Asker;
use crate::events::{
    BlockUpdated, CompetitionMadeBlock, CompetitionMadeKnockout, CompetitionMadeSwiss, Event,
    KnockoutUpdated, Number, SwissUpdated,
};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::competition_name::CompetitionName;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::tie_break::TieBreak;

impl Tournament {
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
}
