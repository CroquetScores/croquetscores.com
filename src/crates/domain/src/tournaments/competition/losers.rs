//! A losers knockout's places, filled by the losers of another knockout and cleared again.

use super::competition_type::CompetitionType;
use super::error::CompetitionError;
use super::{Competition, CompetitionPlayer, CompetitionPlayerId, order_of_place};
use crate::accounts::account::AccountId;
use crate::events::{
    CompetitionByeRemoved, CompetitionPlayerEntered, CompetitionPlayerRemoved, Event, Number,
};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::tournament_player::TournamentPlayerId;

impl Competition {
    // The place of a losers knockout `place` names, if the competition is a losers knockout and the
    // draw has that place.
    fn losers_place(told: &CompetitionType, place: i64) -> Result<u64, CompetitionError> {
        let Some(draw) = told.draw() else {
            return Err(CompetitionError::NotALosersKnockout);
        };
        if !told.is_losers() {
            return Err(CompetitionError::NotALosersKnockout);
        }
        match u64::try_from(place) {
            Ok(index) if index < draw.places() => Ok(index),
            _ => Err(CompetitionError::NoSuchPlace),
        }
    }

    fn holder_of(&self, place: i64) -> Option<CompetitionPlayer> {
        let order = order_of_place(u64::try_from(place).ok()?);
        self.all_players()
            .into_iter()
            .find(|player| player.order() == order)
    }

    // Whether a game in use was played by whoever is in `place`, or in the place it is drawn against,
    // whose player goes through when it is a bye. A change to either would change a match that has
    // been played on.
    fn place_has_been_played_on(&self, place: i64) -> bool {
        [place, place ^ 1].into_iter().any(|each| {
            self.holder_of(each)
                .is_some_and(|holder| !holder.is_bye() && self.has_games_in_use(holder.id()))
        })
    }

    fn take_out(&mut self, holder: &CompetitionPlayer, by: &AccountId, at: ReadOnlyDate) {
        if holder.is_bye() {
            self.record(Event::CompetitionByeRemoved(CompetitionByeRemoved {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                order: Number::from(holder.order()),
            }));
        } else {
            self.record(Event::CompetitionPlayerRemoved(CompetitionPlayerRemoved {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: holder.id().to_string(),
            }));
        }
    }

    /// That the player `id` loses in the place `place` of a losers knockout: the tournament player
    /// `loser`, or a bye where the match had nobody to lose it (`loser` is then `None`). A place that
    /// already has them, or has been played on, is left as it is.
    ///
    /// # Errors
    ///
    /// `Competition.NotALosersKnockout` for anything but a losers knockout, and
    /// `Competition.NoSuchPlace` for a place the draw does not have.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, and the bye's id is
    /// written as an id.
    pub fn enter_loser(
        &mut self,
        id: &CompetitionPlayerId,
        loser: Option<&TournamentPlayerId>,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let index = Self::losers_place(told, place)?;
        // A player who has played from another place is not put in a second one, as a result swapped
        // across two matches would do. The next time this is asked, once that place has been changed,
        // they are let in.
        if let Some(loser) = loser {
            let order = order_of_place(index);
            let played_elsewhere = self.players().iter().any(|player| {
                player.tournament_player() == loser
                    && player.order() != order
                    && self.has_games_in_use(player.id())
            });
            if played_elsewhere {
                return Ok(());
            }
        }
        if let Some(holder) = self.holder_of(place) {
            let same = match loser {
                None => holder.is_bye(),
                Some(loser) => !holder.is_bye() && holder.tournament_player() == loser,
            };
            if same || self.place_has_been_played_on(place) {
                return Ok(());
            }
            self.take_out(&holder, by, at);
        }
        let order = order_of_place(index);
        match loser {
            None => self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: CompetitionPlayerId::bye().to_string(),
                tournament_player_id: TournamentPlayerId::bye().to_string(),
                order: Number::from(order),
            })),
            Some(loser) => self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
                tournament_player_id: loser.to_string(),
                order: Number::from(order),
            })),
        }
        Ok(())
    }

    /// That nobody has lost the match of `place` any more, as when the game that decided it is set
    /// aside: whoever was put there is taken out again. A place with nobody in it records nothing, and
    /// neither does one that has been played on.
    ///
    /// # Errors
    ///
    /// `Competition.NotALosersKnockout` and `Competition.NoSuchPlace`, as `enter_loser`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, and the bye's id is
    /// written as an id.
    pub fn clear_loser(
        &mut self,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        Self::losers_place(told, place)?;
        let Some(holder) = self.holder_of(place) else {
            return Ok(());
        };
        if self.place_has_been_played_on(place) {
            return Ok(());
        }
        self.take_out(&holder, by, at);
        Ok(())
    }
}
