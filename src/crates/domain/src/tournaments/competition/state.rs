//! What a competition is, as what has happened to it leaves it: its players, byes, games and
//! withdrawals, how each recorded event is applied to them, and how the events are read back.

use super::error::CompetitionError;
use super::value_objects::carry_forward::{CarryForward, CarryForwardCounts};
use super::value_objects::score::Score;
use super::{
    CompetitionKind, CompetitionPlayer, CompetitionPlayerId, Game, GameId, Match, knockout_play,
};
use crate::aggregate_root::State;
use crate::events::{Event, Number};
use crate::id::IdError;
use crate::tournaments::orders::{ORDER_STEP, check_order};
use crate::tournaments::team_player::TeamPlayerId;
use crate::tournaments::tournament_player::TournamentPlayerId;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::validation::Code;
use std::str::FromStr;

fn unreadable(what: &str, why: impl std::fmt::Display) -> CompetitionError {
    CompetitionError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn written_order(number: &Number) -> Result<i64, CompetitionError> {
    let written = number.as_f64().unwrap_or(f64::NAN);
    check_order(written).map_err(|why| unreadable("the order", why.code()))
}

fn written_player(written: &str) -> Result<CompetitionPlayerId, CompetitionError> {
    CompetitionPlayerId::from_str(written).map_err(|why| unreadable("the player", why.code()))
}

// A game's player: a player entered in the competition, or, in a test, a player of a team by their
// id in it. Read as either in any competition: a game is only ever added between the players the
// competition has, so a block's game kept naming a player of a team was never added. One written as
// a player of a team that is not a team player's id is unreadable for what is wrong with it, and
// not for being of the wrong kind.
fn written_game_player(written: &str) -> Result<CompetitionPlayerId, CompetitionError> {
    match TeamPlayerId::from_str(written) {
        Ok(player) => Ok(CompetitionPlayerId::from(&player)),
        Err(IdError::WrongKind) => CompetitionPlayerId::from_str(written),
        Err(other) => Err(other),
    }
    .map_err(|why| unreadable("the player", why.code()))
}

fn written_tournament_player(written: &str) -> Result<TournamentPlayerId, CompetitionError> {
    TournamentPlayerId::from_str(written)
        .map_err(|why| unreadable("the tournament player", why.code()))
}

fn written_game(written: &str) -> Result<GameId, CompetitionError> {
    GameId::from_str(written).map_err(|why| unreadable("the game", why.code()))
}

fn carry_forward_of(
    match_wins: Option<&Number>,
    match_losses: Option<&Number>,
    game_wins: Option<&Number>,
    game_losses: Option<&Number>,
    hoops_for: Option<&Number>,
    hoops_against: Option<&Number>,
    net_sf: Option<&Number>,
) -> Result<CarryForward, CompetitionError> {
    let counted = |number: Option<&Number>| number.and_then(Number::as_f64);
    CarryForward::new(CarryForwardCounts {
        match_wins: counted(match_wins),
        match_losses: counted(match_losses),
        game_wins: counted(game_wins),
        game_losses: counted(game_losses),
        hoops_for: counted(hoops_for),
        hoops_against: counted(hoops_against),
        net_sf: counted(net_sf),
    })
    .map_err(|why| CompetitionError::CarryForward(why.code().as_str()))
}

// A bye as the competition holds it: nobody, filling the place at `order`.
fn bye_at(order: i64) -> CompetitionPlayer {
    CompetitionPlayer::kept(
        CompetitionPlayerId::bye(),
        TournamentPlayerId::bye(),
        order,
        false,
        CarryForward::none(),
    )
}

/// What a competition is made of, as its events leave it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompetitionState {
    // The players, byes excepted.
    pub(super) players: Vec<CompetitionPlayer>,
    // A knockout's byes, by their orders: every bye has the same id, so its order is what tells one
    // from another.
    pub(super) byes: Vec<i64>,
    pub(super) games: Vec<Game>,
    // Those withdrawn, in the order they withdrew, since a knockout's match between two of them went
    // to whoever withdrew later.
    withdrawals: Vec<CompetitionPlayerId>,
}

impl CompetitionState {
    fn player_mut(&mut self, id: &CompetitionPlayerId) -> Option<&mut CompetitionPlayer> {
        self.players.iter_mut().find(|player| player.id() == id)
    }

    fn game_mut(&mut self, id: &GameId) -> Option<&mut Game> {
        self.games.iter_mut().find(|game| game.id() == id)
    }

    // Every player and bye, lowest order first.
    pub(super) fn all_players(&self) -> Vec<CompetitionPlayer> {
        let mut all: Vec<CompetitionPlayer> = self
            .players
            .iter()
            .cloned()
            .chain(self.byes.iter().map(|order| bye_at(*order)))
            .collect();
        all.sort_by_key(CompetitionPlayer::order);
        all
    }

    // The games that count: neither archived nor withdrawn.
    pub(super) fn counting(&self) -> Vec<Game> {
        self.games
            .iter()
            .filter(|game| !game.archived() && !game.withdrawn())
            .cloned()
            .collect()
    }

    // The matches of a knockout with `draw` as these players and games play it out.
    pub(super) fn play(&self, draw: &KnockoutDraw, losers: bool) -> Vec<Match> {
        self.play_excluding(draw, losers, None)
    }

    // The matches as they would be were the game `without` not counting.
    pub(super) fn play_excluding(
        &self,
        draw: &KnockoutDraw,
        losers: bool,
        without: Option<&GameId>,
    ) -> Vec<Match> {
        let counting: Vec<Game> = self
            .counting()
            .into_iter()
            .filter(|game| Some(game.id()) != without)
            .collect();
        knockout_play(
            draw,
            &self.all_players(),
            &self.withdrawals,
            &counting,
            losers,
        )
    }

    // Whether a game that counts is in none of the matches of the knockout: played by somebody who
    // had not got to it.
    pub(super) fn leaves_games_behind(&self, draw: &KnockoutDraw, losers: bool) -> bool {
        let play = self.play(draw, losers);
        self.counting().iter().any(|game| {
            !play
                .iter()
                .any(|found| found.games.iter().any(|each| each.id() == game.id()))
        })
    }

    fn reverse_withdrawal_in_place(&mut self, id: &CompetitionPlayerId) {
        if let Some(player) = self.player_mut(id) {
            *player = player.reverse_withdrawal();
        }
        self.withdrawals.retain(|each| each != id);
    }

    fn archive_game_in_place(&mut self, id: &GameId) {
        if let Some(game) = self.game_mut(id) {
            *game = game.archive();
        }
    }

    // The index, among the games, of the game next to `id` among those in use: above it when `up`,
    // below it otherwise. Archived and withdrawn games are passed over.
    pub(super) fn neighbour_in_use(&self, id: &GameId, up: bool) -> Option<usize> {
        let in_use: Vec<usize> = self
            .games
            .iter()
            .enumerate()
            .filter(|(_, game)| !game.archived() && !game.withdrawn())
            .map(|(index, _)| index)
            .collect();
        let place = in_use
            .iter()
            .position(|index| self.games[*index].id() == id)?;
        let other = if up {
            place.checked_sub(1)
        } else {
            place.checked_add(1)
        }?;
        in_use.get(other).copied()
    }

    // The state as it would be with `id` not withdrawn, for looking ahead before a change is kept.
    pub(super) fn with_withdrawal_reversed(&self, id: &CompetitionPlayerId) -> Self {
        let mut next = self.clone();
        next.reverse_withdrawal_in_place(id);
        next
    }

    // The state as it would be with the game `id` archived, for looking ahead before it is kept.
    pub(super) fn with_game_archived(&self, id: &GameId) -> Self {
        let mut next = self.clone();
        next.archive_game_in_place(id);
        next
    }
}

// The events a competition is made from, a part to its players and a part to its games, which
// `apply` hands each event to by its kind. Each passes over what is not its own, which `apply`
// never hands it.
impl CompetitionState {
    fn apply_to_its_players(&mut self, event: &Event) -> Result<(), CompetitionError> {
        match event {
            Event::CompetitionPlayerEntered(entered) => {
                let id = written_player(&entered.player_id)?;
                let order = written_order(&entered.order)?;
                if id == CompetitionPlayerId::bye() {
                    self.byes.push(order);
                } else {
                    self.players.push(CompetitionPlayer::kept(
                        id,
                        written_tournament_player(&entered.tournament_player_id)?,
                        order,
                        false,
                        CarryForward::none(),
                    ));
                }
            }
            Event::CompetitionPlayerMoved(moved) => {
                let id = written_player(&moved.player_id)?;
                let order = written_order(&moved.order)?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had.with_order(order);
                    *had = changed;
                }
            }
            Event::CompetitionByeMoved(moved) => {
                let from = written_order(&moved.from_order)?;
                let order = written_order(&moved.order)?;
                if let Some(bye) = self.byes.iter_mut().find(|each| **each == from) {
                    *bye = order;
                }
            }
            Event::CompetitionByeRemoved(removed) => {
                let order = written_order(&removed.order)?;
                self.byes.retain(|each| *each != order);
            }
            Event::CompetitionPlayersSpacedOut(spaced) => {
                // Spaced out in the order the players and byes are in, a bye listed as the bye's id.
                let mut byes = Vec::new();
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    let id = written_player(written)?;
                    #[expect(
                        clippy::cast_possible_wrap,
                        reason = "a competition's players are far fewer than i64::MAX"
                    )]
                    let order = (index as i64 + 1) * ORDER_STEP;
                    if id == CompetitionPlayerId::bye() {
                        byes.push(order);
                    } else if let Some(had) = self.player_mut(&id) {
                        let changed = had.with_order(order);
                        *had = changed;
                    }
                }
                if !byes.is_empty() {
                    self.byes = byes;
                }
            }
            Event::CompetitionPlayerWithdrawn(withdrawn) => {
                let id = written_player(&withdrawn.player_id)?;
                let order = written_order(&withdrawn.order)?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had.withdraw().with_order(order);
                    *had = changed;
                }
                self.withdrawals.push(id);
            }
            Event::CompetitionPlayerWithdrawalReversed(reversed) => {
                let id = written_player(&reversed.player_id)?;
                self.reverse_withdrawal_in_place(&id);
            }
            Event::CompetitionPlayerCarryForwardChanged(changed) => {
                let id = written_player(&changed.player_id)?;
                let carry_forward = carry_forward_of(
                    changed.match_wins.as_ref(),
                    changed.match_losses.as_ref(),
                    changed.game_wins.as_ref(),
                    changed.game_losses.as_ref(),
                    changed.hoops_for.as_ref(),
                    changed.hoops_against.as_ref(),
                    changed.net_sf.as_ref(),
                )?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had
                        .with_carry_forward(carry_forward)
                        .map_err(CompetitionError::from)?;
                    *had = changed;
                }
            }
            Event::CompetitionPlayerRemoved(removed) => {
                let id = written_player(&removed.player_id)?;
                self.players.retain(|player| player.id() != &id);
                self.withdrawals.retain(|each| each != &id);
                // Only archived games are left with a removed player, since one in use is refused;
                // they go with the player, as an archived game would be against somebody no longer
                // there.
                self.games.retain(|game| !game.involves(&id));
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_its_games(&mut self, event: &Event) -> Result<(), CompetitionError> {
        match event {
            Event::CompetitionGameAdded(added) => {
                let winner_score = Score::kept(&added.winner_score, added.winner_marked)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                let loser_score = Score::kept(&added.loser_score, false)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                self.games.push(Game::kept(
                    written_game(&added.game_id)?,
                    written_game_player(&added.winner_id)?,
                    written_game_player(&added.loser_id)?,
                    (winner_score, loser_score),
                ));
            }
            Event::CompetitionGameArchived(archived) => {
                let id = written_game(&archived.game_id)?;
                self.archive_game_in_place(&id);
            }
            Event::CompetitionGameWithdrawn(withdrawn) => {
                let id = written_game(&withdrawn.game_id)?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.withdraw();
                    *game = changed;
                }
            }
            Event::CompetitionGameWithdrawalReversed(reversed) => {
                let id = written_game(&reversed.game_id)?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.reverse_withdrawal();
                    *game = changed;
                }
            }
            Event::CompetitionGameMoved(moved) => {
                let id = written_game(&moved.game_id)?;
                let index = self.games.iter().position(|game| game.id() == &id);
                let other = self.neighbour_in_use(&id, moved.direction == "up");
                if let (Some(index), Some(other)) = (index, other) {
                    self.games.swap(index, other);
                }
            }
            Event::CompetitionGameRestored(restored) => {
                let id = written_game(&restored.game_id)?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.restore();
                    *game = changed;
                }
            }
            Event::CompetitionGameCorrected(corrected) => {
                let id = written_game(&corrected.game_id)?;
                let winner_score = Score::kept(&corrected.winner_score, corrected.winner_marked)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                let loser_score = Score::kept(&corrected.loser_score, false)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                let winner = corrected
                    .winner_id
                    .as_deref()
                    .map(written_game_player)
                    .transpose()?;
                let loser = corrected
                    .loser_id
                    .as_deref()
                    .map(written_game_player)
                    .transpose()?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.corrected(
                        winner.unwrap_or_else(|| game.winner().clone()),
                        loser.unwrap_or_else(|| game.loser().clone()),
                        (winner_score, loser_score),
                    );
                    *game = changed;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl State for CompetitionState {
    type Event = Event;
    type Kind = CompetitionKind;
    type Error = CompetitionError;

    /// How `event` changes this, as [`State::apply`] says.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id.
    fn apply(&mut self, event: &Event) -> Result<(), CompetitionError> {
        match event {
            Event::CompetitionPlayerEntered(_)
            | Event::CompetitionPlayerMoved(_)
            | Event::CompetitionByeMoved(_)
            | Event::CompetitionByeRemoved(_)
            | Event::CompetitionPlayersSpacedOut(_)
            | Event::CompetitionPlayerWithdrawn(_)
            | Event::CompetitionPlayerWithdrawalReversed(_)
            | Event::CompetitionPlayerCarryForwardChanged(_)
            | Event::CompetitionPlayerRemoved(_) => self.apply_to_its_players(event),
            Event::CompetitionGameAdded(_)
            | Event::CompetitionGameArchived(_)
            | Event::CompetitionGameWithdrawn(_)
            | Event::CompetitionGameWithdrawalReversed(_)
            | Event::CompetitionGameMoved(_)
            | Event::CompetitionGameRestored(_)
            | Event::CompetitionGameCorrected(_) => self.apply_to_its_games(event),
            other => Err(unreadable(
                "the event",
                format_args!("is not one a competition is made from: {other:?}"),
            )),
        }
    }
}
