//! A competition's players and byes, entered, moved, placed, withdrawn and removed, and its
//! orders spaced out to make room for them.

use super::competition_type::CompetitionType;
use super::error::CompetitionError;
use super::value_objects::carry_forward::{CarryForward, CarryForwardCount, CarryForwardCounts};
use super::{Competition, CompetitionPlayer, CompetitionPlayerError, CompetitionPlayerId};
use crate::accounts::account::AccountId;
use crate::events::{
    CompetitionByeMoved, CompetitionByeRemoved, CompetitionPlayerCarryForwardChanged,
    CompetitionPlayerEntered, CompetitionPlayerMoved, CompetitionPlayerRemoved,
    CompetitionPlayerWithdrawalReversed, CompetitionPlayerWithdrawn, CompetitionPlayersSpacedOut,
    Event, Number,
};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::orders::{Direction, check_order, order_past};
use crate::tournaments::tournament_player::TournamentPlayerId;
use crate::validation::Code;
use std::cmp::Ordering;

impl Competition {
    /// That every player and bye is spaced a step apart, in the order they are in.
    ///
    /// # Errors
    ///
    /// Nothing a caller can cause.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, and the bye's id is
    /// written as an id.
    pub fn space_out(&mut self, by: &AccountId, at: ReadOnlyDate) -> Result<(), CompetitionError> {
        let player_ids = self
            .all_players()
            .iter()
            .map(|player| player.id().to_string())
            .collect();
        self.record(Event::CompetitionPlayersSpacedOut(
            CompetitionPlayersSpacedOut {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_ids,
            },
        ));
        Ok(())
    }

    // A losers knockout's players are the losers of another, so they are not set by hand.
    fn refuse_when_set_automatically(told: &CompetitionType) -> Result<(), CompetitionError> {
        if told.is_losers() {
            return Err(CompetitionError::PlayersSetAutomatically);
        }
        Ok(())
    }

    // A knockout's draw is fixed once a game in it counts.
    fn refuse_once_draw_fixed(&self, told: &CompetitionType) -> Result<(), CompetitionError> {
        if told.is_knockout() && !self.counting_games().is_empty() {
            return Err(CompetitionError::DrawFixed);
        }
        Ok(())
    }

    // A knockout's draw is full once its players and byes fill its places.
    fn refuse_once_draw_full(&self, told: &CompetitionType) -> Result<(), CompetitionError> {
        match told.draw() {
            Some(draw) if self.all_players().len() as u64 >= draw.places() => {
                Err(CompetitionError::DrawFull)
            }
            _ => Ok(()),
        }
    }

    /// That the tournament player `tournament_player` is entered as the player `id`, given the order
    /// the tournament has them at, or the order after the player who has it, spaced out first where
    /// there is no room.
    ///
    /// # Errors
    ///
    /// `Competition.PlayerAlreadyEntered` where the tournament player is already in it, the knockout
    /// refusals (`PlayersSetAutomatically`, `DrawFixed`, `DrawFull`), and an order rule the
    /// tournament's order breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and once they are spaced out there is room to move into. Nor where `order_past`
    /// does, and it says why it does not.
    pub fn enter_player(
        &mut self,
        id: &CompetitionPlayerId,
        tournament_player: &TournamentPlayerId,
        tournament_order: f64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let tournament_order = check_order(tournament_order)
            .map_err(|why| CompetitionError::Player(CompetitionPlayerError::from(why)))?;
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        if self
            .players()
            .iter()
            .any(|player| player.tournament_player() == tournament_player)
        {
            return Err(CompetitionError::PlayerAlreadyEntered);
        }
        self.refuse_once_draw_full(told)?;
        let order = self.order_for_entering(tournament_order, by, at)?;
        self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            tournament_player_id: tournament_player.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // The order a player entered at `wanted` is given: `wanted` itself, or the order just after the
    // player or bye who has it, spacing out first where there is no room there.
    fn order_for_entering(
        &mut self,
        wanted: i64,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<i64, CompetitionError> {
        let Some(holder) = self
            .all_players()
            .iter()
            .position(|player| player.order() == wanted)
        else {
            return Ok(wanted);
        };
        if let Some(order) = self.order_past_at(holder, Direction::Down) {
            return Ok(order);
        }
        self.space_out(by, at)?;
        Ok(self
            .order_past_at(holder, Direction::Down)
            .expect("spaced out, there is room after the player who has the order"))
    }

    /// That the tournament player `tournament_player` is entered as the player `id` in `place` of
    /// the competition's order, the first being 1, whatever their order in the tournament: whoever
    /// was in that place, and everyone after, comes one place later.
    ///
    /// # Errors
    ///
    /// As `enter_player`, and `Competition.NoSuchPlace` for a place past the one after the last.
    ///
    /// # Panics
    ///
    /// Never in practice, as `enter_player` says.
    pub fn enter_player_in_place(
        &mut self,
        id: &CompetitionPlayerId,
        tournament_player: &TournamentPlayerId,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        if self
            .players()
            .iter()
            .any(|player| player.tournament_player() == tournament_player)
        {
            return Err(CompetitionError::PlayerAlreadyEntered);
        }
        self.refuse_once_draw_full(told)?;
        let order = self.order_for_place(place, by, at)?;
        self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            tournament_player_id: tournament_player.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // The order an entry entered in `place` is given: just before whoever has that place now, or
    // after every entry where the place is the one after the last. A draw has no gaps, so a place
    // further on than that is refused. Spaced out first where there is no room.
    fn order_for_place(
        &mut self,
        place: i64,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<i64, CompetitionError> {
        let entries = self.all_players().len();
        let index = usize::try_from(place)
            .ok()
            .and_then(|place| place.checked_sub(1))
            .filter(|index| *index <= entries)
            .ok_or(CompetitionError::NoSuchPlace)?;
        if index == entries {
            return Ok(self.order_after_every_player());
        }
        if let Some(order) = self.order_past_at(index, Direction::Up) {
            return Ok(order);
        }
        self.space_out(by, at)?;
        Ok(self
            .order_past_at(index, Direction::Up)
            .expect("spaced out, there is room before the one in the place"))
    }

    // The order past the player or bye at `index` in the order all of them are in, in the direction
    // given, counting every one, withdrawn or not. By place, since spacing out changes the orders and
    // not the places.
    fn order_past_at(&self, index: usize, direction: Direction) -> Option<i64> {
        let orders: Vec<i64> = self
            .all_players()
            .iter()
            .map(CompetitionPlayer::order)
            .collect();
        order_past(&orders, index, direction)
    }

    /// That a bye is entered in a knockout, after the highest order there is: last, unless a place
    /// is given, as `enter_bye_in_place` takes one.
    ///
    /// # Errors
    ///
    /// `Competition.ByeOutsideKnockout` for anything but a knockout, and the knockout refusals.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, and the bye's id is
    /// written as an id. Nor where `Competition::order_after_every_player` does, and it says why it
    /// does not.
    pub fn enter_bye(
        &mut self,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !told.is_knockout() {
            return Err(CompetitionError::ByeOutsideKnockout);
        }
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        self.refuse_once_draw_full(told)?;
        let order = self.order_after_every_player();
        self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: CompetitionPlayerId::bye().to_string(),
            tournament_player_id: TournamentPlayerId::bye().to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That a bye is entered in a knockout in `place` of the competition's order, the first being 1:
    /// whoever was in that place, and everyone after, comes one place later.
    ///
    /// # Errors
    ///
    /// As `enter_bye`, and `Competition.NoSuchPlace` for a place past the one after the last.
    ///
    /// # Panics
    ///
    /// Never in practice, as `enter_bye` says, and once they are spaced out there is room to enter
    /// into.
    pub fn enter_bye_in_place(
        &mut self,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !told.is_knockout() {
            return Err(CompetitionError::ByeOutsideKnockout);
        }
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        self.refuse_once_draw_full(told)?;
        let order = self.order_for_place(place, by, at)?;
        self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: CompetitionPlayerId::bye().to_string(),
            tournament_player_id: TournamentPlayerId::bye().to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // Where the player or bye at `mover` moves to, a place up or down among those who have not
    // withdrawn, just past the one it passes. Returns the order it is at (which spacing out may have
    // changed) and the order it moves to, or nothing where it passes nobody.
    fn moved_target(
        &mut self,
        mover: i64,
        direction: Direction,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<Option<(i64, i64)>, CompetitionError> {
        let all = self.all_players();
        let Some(mover_index) = all.iter().position(|player| player.order() == mover) else {
            return Ok(None);
        };
        let playing: Vec<usize> = all
            .iter()
            .enumerate()
            .filter(|(_, player)| !player.withdrawn())
            .map(|(index, _)| index)
            .collect();
        let Some(place) = playing.iter().position(|index| *index == mover_index) else {
            return Ok(None);
        };
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| playing.get(index).copied());
        let Some(passed) = passed else {
            return Ok(None);
        };
        if let Some(to) = self.order_past_at(passed, direction) {
            return Ok(Some((mover, to)));
        }
        self.space_out(by, at)?;
        let from = self.all_players()[mover_index].order();
        let to = self
            .order_past_at(passed, direction)
            .expect("spaced out, there is room to move into");
        Ok(Some((from, to)))
    }

    /// That the player `id` is moved a place up or down among those who have not withdrawn: just
    /// before the one above, or just after the one below. Moving the first up or the last down
    /// records nothing.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, `CompetitionPlayer.Withdrawn` for a withdrawn player, and the
    /// knockout refusals (`PlayersSetAutomatically`, `DrawFixed`).
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and once they are spaced out there is room to move into. Nor where `order_past`
    /// does, and it says why it does not.
    pub fn move_player(
        &mut self,
        id: &CompetitionPlayerId,
        direction: Direction,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let player = self.player_found(id)?;
        player.ensure_movable()?;
        let order = player.order();
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        let Some((_, to)) = self.moved_target(order, direction, by, at)? else {
            return Ok(());
        };
        self.record(Event::CompetitionPlayerMoved(CompetitionPlayerMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(to),
        }));
        Ok(())
    }

    /// That the bye with the order `order` is moved a place, as a player is.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer` where no bye has that order, and the knockout refusals.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and once they are spaced out there is room to move into. Nor where `order_past`
    /// does, and it says why it does not.
    pub fn move_bye(
        &mut self,
        order: i64,
        direction: Direction,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !self.root.state().byes.contains(&order) {
            return Err(CompetitionError::NoSuchPlayer);
        }
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        let Some((from, to)) = self.moved_target(order, direction, by, at)? else {
            return Ok(());
        };
        self.record(Event::CompetitionByeMoved(CompetitionByeMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            from_order: Number::from(from),
            order: Number::from(to),
        }));
        Ok(())
    }

    // Where the player or bye at `mover` goes when put in `place`, the first being 1, counting every
    // entry, byes and withdrawn ones included, since a withdrawn player keeps their place in a
    // knockout's draw and an app reads the places so. It goes just past whoever is in that place
    // now, as a move up or down past them would put it. Returns the order it is at (which spacing
    // out may have changed) and the order it goes to, or nothing where it is in that place already.
    fn placed_target(
        &mut self,
        mover: i64,
        place: i64,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<Option<(i64, i64)>, CompetitionError> {
        let all = self.all_players();
        let target = usize::try_from(place)
            .ok()
            .and_then(|place| place.checked_sub(1))
            .filter(|index| *index < all.len())
            .ok_or(CompetitionError::NoSuchPlace)?;
        let Some(mover_index) = all.iter().position(|player| player.order() == mover) else {
            return Ok(None);
        };
        let direction = match target.cmp(&mover_index) {
            Ordering::Less => Direction::Up,
            Ordering::Greater => Direction::Down,
            Ordering::Equal => return Ok(None),
        };
        if let Some(to) = self.order_past_at(target, direction) {
            return Ok(Some((mover, to)));
        }
        self.space_out(by, at)?;
        let from = self.all_players()[mover_index].order();
        let to = self
            .order_past_at(target, direction)
            .expect("spaced out, there is room to move into");
        Ok(Some((from, to)))
    }

    /// That the player `id` is put in `place` of the competition's order, the first being 1,
    /// counting every entry: just before whoever is there where that is higher up, just after them
    /// where it is lower down. Putting a player in the place they have records nothing.
    ///
    /// # Errors
    ///
    /// As `move_player`, and `Competition.NoSuchPlace` for a place the competition has no entry in.
    ///
    /// # Panics
    ///
    /// Never in practice, as `move_player` says.
    pub fn place_player(
        &mut self,
        id: &CompetitionPlayerId,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let player = self.player_found(id)?;
        player.ensure_movable()?;
        let order = player.order();
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        let Some((_, to)) = self.placed_target(order, place, by, at)? else {
            return Ok(());
        };
        self.record(Event::CompetitionPlayerMoved(CompetitionPlayerMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(to),
        }));
        Ok(())
    }

    /// That the bye with the order `order` is put in `place`, as a player is.
    ///
    /// # Errors
    ///
    /// As `move_bye`, and `Competition.NoSuchPlace` for a place the competition has no entry in.
    ///
    /// # Panics
    ///
    /// Never in practice, as `move_bye` says.
    pub fn place_bye(
        &mut self,
        order: i64,
        place: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !self.root.state().byes.contains(&order) {
            return Err(CompetitionError::NoSuchPlayer);
        }
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        let Some((from, to)) = self.placed_target(order, place, by, at)? else {
            return Ok(());
        };
        self.record(Event::CompetitionByeMoved(CompetitionByeMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            from_order: Number::from(from),
            order: Number::from(to),
        }));
        Ok(())
    }

    /// That the player `id` withdraws: they stay in the competition with their games, and are put
    /// last. In a knockout they keep their place.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`. Withdrawing one who has withdrawn records nothing.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, and the bye's id is
    /// written as an id. Nor where `Competition::order_after_every_player` does, and it says why it
    /// does not.
    pub fn withdraw_player(
        &mut self,
        id: &CompetitionPlayerId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let player = self.player_found(id)?;
        if player.withdrawn() {
            return Ok(());
        }
        let order = if told.is_knockout() {
            player.order()
        } else {
            self.order_after_every_player()
        };
        self.record(Event::CompetitionPlayerWithdrawn(
            CompetitionPlayerWithdrawn {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
                order: Number::from(order),
            },
        ));
        Ok(())
    }

    /// That the withdrawal of the player `id` is reversed. One who has not withdrawn is left as they
    /// are.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, and `Competition.WinnerHasPlayedOn` where a knockout would be left
    /// with a game that counts in none of its matches.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    pub fn reverse_withdrawal(
        &mut self,
        id: &CompetitionPlayerId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !self.player_found(id)?.withdrawn() {
            return Ok(());
        }
        if let Some(draw) = told.draw() {
            let next = self.root.state().with_withdrawal_reversed(id);
            if next.leaves_games_behind(draw, told.is_losers()) {
                return Err(CompetitionError::WinnerHasPlayedOn);
            }
        }
        self.record(Event::CompetitionPlayerWithdrawalReversed(
            CompetitionPlayerWithdrawalReversed {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
            },
        ));
        Ok(())
    }

    /// That the player `id` carries `counts` forward in place of what they carried, so a count left
    /// out is taken away. A knockout has no standings for it to count in.
    ///
    /// # Errors
    ///
    /// `Competition.NoStandings` for a knockout, `Competition.NoSuchPlayer`,
    /// `CompetitionPlayer.Withdrawn` for a withdrawn player, and a carry forward's own refusal.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn change_carry_forward(
        &mut self,
        id: &CompetitionPlayerId,
        counts: CarryForwardCounts,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if told.is_knockout() {
            return Err(CompetitionError::NoStandings);
        }
        let player = self.player_found(id)?;
        let carry_forward = CarryForward::new(counts)
            .map_err(|why| CompetitionError::CarryForward(why.code().as_str()))?;
        let changed = player.with_carry_forward(carry_forward)?;
        if &changed == player {
            return Ok(());
        }
        let count = |which: CarryForwardCount| carry_forward.of(which).map(Number::from);
        self.record(Event::CompetitionPlayerCarryForwardChanged(
            CompetitionPlayerCarryForwardChanged {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
                match_wins: count(CarryForwardCount::MatchWins),
                match_losses: count(CarryForwardCount::MatchLosses),
                game_wins: count(CarryForwardCount::GameWins),
                game_losses: count(CarryForwardCount::GameLosses),
                hoops_for: count(CarryForwardCount::HoopsFor),
                hoops_against: count(CarryForwardCount::HoopsAgainst),
                net_sf: count(CarryForwardCount::NetSf),
            },
        ));
        Ok(())
    }

    /// That the player `id`, entered by mistake, is taken out of the competition.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, `CompetitionPlayer.Withdrawn` for a withdrawn player,
    /// `CompetitionPlayer.HasGames` for one with games in use, and the knockout refusals.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn remove_player(
        &mut self,
        id: &CompetitionPlayerId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let player = self.player_found(id)?;
        player.ensure_removable(self.has_games_in_use(id))?;
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        self.record(Event::CompetitionPlayerRemoved(CompetitionPlayerRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the bye with the order `order`, entered by mistake, is taken out.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer` where no bye has that order, and the knockout refusals.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn remove_bye(
        &mut self,
        order: i64,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !self.root.state().byes.contains(&order) {
            return Err(CompetitionError::NoSuchPlayer);
        }
        Self::refuse_when_set_automatically(told)?;
        self.refuse_once_draw_fixed(told)?;
        self.record(Event::CompetitionByeRemoved(CompetitionByeRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the player of the archived tournament player `tournament_player` is taken out of the
    /// competition, withdrawn or not. A tournament player not in it records nothing.
    ///
    /// Unlike removing a player by
    /// hand, this is not refused in a
    /// losers knockout: the archiving
    /// is the tournament's to have
    /// done, and whoever holds the
    /// place goes with it.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.HasGames` for one with games in use, and `Competition.DrawFixed` in a knockout
    /// with a game in use.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn remove_archived_player(
        &mut self,
        tournament_player: &TournamentPlayerId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let Some(player) = self
            .players()
            .into_iter()
            .find(|player| player.tournament_player() == tournament_player)
        else {
            return Ok(());
        };
        let id = player.id().clone();
        player.ensure_removable_as_archived(self.has_games_in_use(&id))?;
        self.refuse_once_draw_fixed(told)?;
        self.record(Event::CompetitionPlayerRemoved(CompetitionPlayerRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }
}
