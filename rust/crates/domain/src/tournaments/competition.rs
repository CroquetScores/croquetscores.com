//! One of a tournament's competitions, and the players and games in it. Kept as a stream of its
//! own, under the id the tournament gave it, so that a competition's games are not read with every
//! page of the tournament.

use crate::accounts::account_id::AccountId;
use crate::common::aggregate_root::{AggregateRoot, State};
use crate::common::orders::{Direction, ORDER_STEP, check_order, order_after, order_past};
use crate::common::read_only_date::ReadOnlyDate;
use crate::common::validation::Code;
use crate::events::{
    CompetitionGameAdded, CompetitionGameArchived, CompetitionGameWithdrawn,
    CompetitionPlayerCarryForwardChanged, CompetitionPlayerEntered, CompetitionPlayerMoved,
    CompetitionPlayerRemoved, CompetitionPlayerWithdrawalReversed, CompetitionPlayerWithdrawn,
    CompetitionPlayersSpacedOut, Event, Number,
};
use crate::tournaments::competition_game::{Game, GameId};
use crate::tournaments::competition_id::{CompetitionId, CompetitionKind};
use crate::tournaments::competition_player::{CompetitionPlayer, CompetitionPlayerError};
use crate::tournaments::competition_player_id::CompetitionPlayerId;
use crate::tournaments::competitions::value_objects::carry_forward::{
    CarryForward, CarryForwardCount, CarryForwardCounts,
};
use crate::tournaments::competitions::value_objects::score::Score;
use crate::tournaments::tournament_player_id::TournamentPlayerId;

/// What kind of competition it is, as the tournament tells it: whatever asks says it, since the
/// tournament keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionType {
    /// A block, where players who meet play each other and are ranked by what they win, each match
    /// the best of `best_of` games, and two players who meet in as many matches as there are
    /// `rounds` are not met again.
    Block {
        /// How many games a match is the best of.
        best_of: u64,
        /// How many matches two players can have in the block.
        rounds: u64,
    },
    /// A Swiss.
    Swiss,
    /// A knockout, which has no standings.
    Knockout,
    /// A test, between two teams, whose games are between their players.
    Test,
}

impl CompetitionType {
    /// Whether it is a block or a Swiss, the two kinds with standings.
    #[must_use]
    pub fn is_block_or_swiss(self) -> bool {
        matches!(self, Self::Block { .. } | Self::Swiss)
    }

    /// Whether it is a knockout.
    #[must_use]
    pub fn is_knockout(self) -> bool {
        self == Self::Knockout
    }
}

/// Why a competition refuses what it is asked, or cannot be made from what was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionError {
    /// A player's own rule was broken.
    Player(CompetitionPlayerError),
    /// The tournament player is already in the competition.
    PlayerAlreadyEntered,
    /// The competition has no such player.
    NoSuchPlayer,
    /// The competition has no such game.
    NoSuchGame,
    /// A knockout has no standings for a carry forward to count in.
    NoStandings,
    /// Only a block's or a Swiss's games are withdrawn.
    NotABlockOrSwiss,
    /// The game is archived, and cannot be withdrawn.
    GameArchived,
    /// The match the game would be part of is already decided.
    MatchDecided,
    /// The winner made fewer points than the loser, or as many without a mark where drawn games
    /// are not allowed.
    WinnerNotAhead,
    /// The winner and the loser are the same player, who cannot play themselves.
    SamePlayer,
    /// A carry forward breaks a rule, named as the carry forward names it.
    CarryForward(&'static str),
    /// A score is not one a game can have, named as the score names it.
    Score(&'static str),
    /// A kept event says something a competition cannot be made from.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl CompetitionError {
    /// The code of the refusal, which is the old site's where it has one.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Player(refusal) => refusal.code(),
            Self::PlayerAlreadyEntered => "Competition.PlayerAlreadyEntered",
            Self::NoSuchPlayer => "Competition.NoSuchPlayer",
            Self::NoSuchGame => "Competition.NoSuchGame",
            Self::NoStandings => "Competition.NoStandings",
            Self::NotABlockOrSwiss => "Competition.NotABlockOrSwiss",
            Self::GameArchived => "Game.Archived",
            Self::MatchDecided => "Competition.MatchDecided",
            Self::WinnerNotAhead => "Game.WinnerNotAhead",
            Self::SamePlayer => "Game.SamePlayer",
            Self::CarryForward(code) | Self::Score(code) => code,
            Self::Unreadable { .. } => "Competition.Unreadable",
        }
    }
}

impl From<CompetitionPlayerError> for CompetitionError {
    fn from(refusal: CompetitionPlayerError) -> Self {
        Self::Player(refusal)
    }
}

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
    CompetitionPlayerId::read(written).map_err(|why| unreadable("the player", why.code()))
}

fn written_tournament_player(written: &str) -> Result<TournamentPlayerId, CompetitionError> {
    TournamentPlayerId::read(written).map_err(|why| unreadable("the tournament player", why.code()))
}

fn written_game(written: &str) -> Result<GameId, CompetitionError> {
    GameId::read(written).map_err(|why| unreadable("the game", why.code()))
}

fn carry_forward_of(
    match_wins: &Option<Number>,
    match_losses: &Option<Number>,
    game_wins: &Option<Number>,
    game_losses: &Option<Number>,
    hoops_for: &Option<Number>,
    hoops_against: &Option<Number>,
) -> Result<CarryForward, CompetitionError> {
    let counted = |number: &Option<Number>| number.as_ref().and_then(Number::as_f64);
    CarryForward::from(CarryForwardCounts {
        match_wins: counted(match_wins),
        match_losses: counted(match_losses),
        game_wins: counted(game_wins),
        game_losses: counted(game_losses),
        hoops_for: counted(hoops_for),
        hoops_against: counted(hoops_against),
    })
    .map_err(|why| CompetitionError::CarryForward(why.code().as_str()))
}

// The matches of the best of `best_of` that `games` are cut into, in the order they were added, each
// with whether it is decided: it has every game it is the best of, or one of its two players has won
// more than the other can catch up with in the games left. A drawn game is played, but won by
// neither. Where two players meet in more than one match, the last may not be decided.
fn matches_between<'a>(games: &[&'a Game], best_of: u64) -> Vec<(Vec<&'a Game>, bool)> {
    let mut matches = Vec::new();
    let mut current: Vec<&Game> = Vec::new();
    for game in games {
        current.push(game);
        if is_decided(&current, best_of) {
            matches.push((std::mem::take(&mut current), true));
        }
    }
    if !current.is_empty() {
        matches.push((current, false));
    }
    matches
}

fn is_decided(played: &[&Game], best_of: u64) -> bool {
    let Some(first) = played.first() else {
        return false;
    };
    let won = |player: &CompetitionPlayerId| {
        played
            .iter()
            .filter(|game| !game.drawn() && game.winner() == player)
            .count() as u64
    };
    let left = best_of.saturating_sub(played.len() as u64);
    let ahead = won(first.winner());
    let behind = won(first.loser());
    left == 0 || ahead > behind + left || behind > ahead + left
}

/// What a competition is made of, as its events leave it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompetitionState {
    players: Vec<CompetitionPlayer>,
    games: Vec<Game>,
}

impl CompetitionState {
    fn player_mut(&mut self, id: &CompetitionPlayerId) -> Option<&mut CompetitionPlayer> {
        self.players.iter_mut().find(|player| player.id() == id)
    }

    fn players_by_order(&self) -> Vec<&CompetitionPlayer> {
        let mut players: Vec<&CompetitionPlayer> = self.players.iter().collect();
        players.sort_by_key(|player| player.order());
        players
    }

    fn game_mut(&mut self, id: &GameId) -> Option<&mut Game> {
        self.games.iter_mut().find(|game| game.id() == id)
    }
}

impl State for CompetitionState {
    type Event = Event;
    type Kind = CompetitionKind;
    type Error = CompetitionError;

    fn apply(&mut self, event: &Event) -> Result<(), CompetitionError> {
        match event {
            Event::CompetitionPlayerEntered(entered) => {
                let player = CompetitionPlayer::kept(
                    written_player(&entered.player_id)?,
                    written_tournament_player(&entered.tournament_player_id)?,
                    written_order(&entered.order)?,
                    false,
                    CarryForward::none(),
                );
                self.players.push(player);
            }
            Event::CompetitionPlayerMoved(moved) => {
                let id = written_player(&moved.player_id)?;
                let order = written_order(&moved.order)?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had.with_order(order);
                    *had = changed;
                }
            }
            Event::CompetitionPlayersSpacedOut(spaced) => {
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    let id = written_player(written)?;
                    #[allow(clippy::cast_possible_wrap)]
                    let order = (index as i64 + 1) * ORDER_STEP;
                    if let Some(had) = self.player_mut(&id) {
                        let changed = had.with_order(order);
                        *had = changed;
                    }
                }
            }
            Event::CompetitionPlayerWithdrawn(withdrawn) => {
                let id = written_player(&withdrawn.player_id)?;
                let order = written_order(&withdrawn.order)?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had.withdraw().with_order(order);
                    *had = changed;
                }
            }
            Event::CompetitionPlayerWithdrawalReversed(reversed) => {
                let id = written_player(&reversed.player_id)?;
                if let Some(had) = self.player_mut(&id) {
                    let changed = had.reverse_withdrawal();
                    *had = changed;
                }
            }
            Event::CompetitionPlayerCarryForwardChanged(changed) => {
                let id = written_player(&changed.player_id)?;
                let carry_forward = carry_forward_of(
                    &changed.match_wins,
                    &changed.match_losses,
                    &changed.game_wins,
                    &changed.game_losses,
                    &changed.hoops_for,
                    &changed.hoops_against,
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
                // Only archived games are left with the player, since one with a game in use is
                // not removed; they go with the player, as an archived game would be against
                // somebody no longer there.
                self.games.retain(|game| !game.involves(&id));
            }
            Event::CompetitionGameAdded(added) => {
                let winner_score = Score::kept(&added.winner_score, added.winner_marked)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                let loser_score = Score::kept(&added.loser_score, false)
                    .map_err(|why| CompetitionError::Score(why.code().as_str()))?;
                self.games.push(Game::kept(
                    written_game(&added.game_id)?,
                    written_player(&added.winner_id)?,
                    written_player(&added.loser_id)?,
                    (winner_score, loser_score),
                ));
            }
            Event::CompetitionGameArchived(archived) => {
                let id = written_game(&archived.game_id)?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.archive();
                    *game = changed;
                }
            }
            Event::CompetitionGameWithdrawn(withdrawn) => {
                let id = written_game(&withdrawn.game_id)?;
                if let Some(game) = self.game_mut(&id) {
                    let changed = game.withdraw();
                    *game = changed;
                }
            }
            other => {
                return Err(unreadable(
                    "the event",
                    format_args!("is not one a competition is made from: {other:?}"),
                ));
            }
        }
        Ok(())
    }
}

/// One of a tournament's competitions, with its players and games.
#[derive(Debug)]
pub struct Competition {
    root: AggregateRoot<CompetitionState>,
}

impl Competition {
    /// The competition `events` leave, with no players or games where there are none.
    ///
    /// # Errors
    ///
    /// `Competition.Unreadable` where an event says something a competition cannot be made from.
    pub fn from_stream(id: CompetitionId, events: &[Event]) -> Result<Self, CompetitionError> {
        Ok(Self {
            root: AggregateRoot::rebuilt_from(id, CompetitionState::default(), events)?,
        })
    }

    /// Its players, the withdrawn among them, lowest order first.
    #[must_use]
    pub fn players(&self) -> Vec<&CompetitionPlayer> {
        self.root.state().players_by_order()
    }

    /// The player known by `id`, if the competition has them.
    #[must_use]
    pub fn player(&self, id: &CompetitionPlayerId) -> Option<&CompetitionPlayer> {
        self.root
            .state()
            .players
            .iter()
            .find(|player| player.id() == id)
    }

    /// The competition's games, in the order they were added.
    #[must_use]
    pub fn games(&self) -> &[Game] {
        &self.root.state().games
    }

    /// Whether the player `id` won or lost any game in use. An archived game is not in use.
    #[must_use]
    pub fn has_games_in_use(&self, id: &CompetitionPlayerId) -> bool {
        self.root
            .state()
            .games
            .iter()
            .any(|game| !game.archived() && game.involves(id))
    }

    /// Whether `game` counts for nothing in standings. An archived or withdrawn game does, and in a
    /// block or a Swiss so does a game of a player who has withdrawn, on either side: a player who
    /// left partway met some of the others and not the rest. In a knockout they count.
    #[must_use]
    pub fn counts_for_nothing(&self, game: &Game, told: CompetitionType) -> bool {
        let withdrawn =
            |id: &CompetitionPlayerId| self.player(id).is_some_and(CompetitionPlayer::withdrawn);
        game.archived()
            || game.withdrawn()
            || (told.is_block_or_swiss() && (withdrawn(game.winner()) || withdrawn(game.loser())))
    }

    /// The order after every player there is, counting the withdrawn, so that no order is given
    /// twice.
    #[must_use]
    pub fn order_after_every_player(&self) -> i64 {
        order_after(
            self.root
                .state()
                .players
                .iter()
                .map(CompetitionPlayer::order),
        )
    }

    /// Whether anything has been recorded since the competition was rebuilt, and so is not yet kept.
    #[must_use]
    pub fn recorded(&self) -> &[Event] {
        self.root.recorded()
    }

    /// Hands over what has been recorded, so that it can be kept.
    pub fn hand_over(&mut self) -> Vec<Event> {
        self.root.hand_over()
    }

    fn record(&mut self, event: Event) -> Result<(), CompetitionError> {
        self.root.record(event);
        Ok(())
    }

    fn player_found(
        &self,
        id: &CompetitionPlayerId,
    ) -> Result<&CompetitionPlayer, CompetitionError> {
        self.player(id).ok_or(CompetitionError::NoSuchPlayer)
    }

    // Spaces every player out a step apart, in the order they are in, as the old site does where
    // there is no room between two orders.
    /// That every player is spaced a step apart, in the order they are in.
    ///
    /// # Errors
    ///
    /// Nothing, but for a kept event the competition cannot be made from.
    pub fn space_out(&mut self, by: &AccountId, at: ReadOnlyDate) -> Result<(), CompetitionError> {
        let player_ids = self
            .players()
            .iter()
            .map(|player| player.id().to_string())
            .collect();
        self.record(Event::CompetitionPlayersSpacedOut(
            CompetitionPlayersSpacedOut {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_ids,
            },
        ))
    }

    /// That the tournament player `tournament_player` is entered in the competition as the player
    /// `id`, given the order the tournament has them at, or the order after it where that is taken.
    ///
    /// # Errors
    ///
    /// `Competition.PlayerAlreadyEntered` where the tournament player is already in it, and an
    /// order rule the tournament's order breaks.
    pub fn enter_player(
        &mut self,
        id: &CompetitionPlayerId,
        tournament_player: &TournamentPlayerId,
        tournament_order: f64,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let tournament_order = check_order(tournament_order)
            .map_err(|why| CompetitionError::Player(CompetitionPlayerError::from(why)))?;
        if self
            .players()
            .iter()
            .any(|player| player.tournament_player() == tournament_player)
        {
            return Err(CompetitionError::PlayerAlreadyEntered);
        }
        let order = self.order_for_entering(tournament_order, by, at)?;
        self.record(Event::CompetitionPlayerEntered(CompetitionPlayerEntered {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            tournament_player_id: tournament_player.to_string(),
            order: Number::from(order),
        }))
    }

    // The order a player entered at `wanted` is given: `wanted` itself, or the order just after the
    // player who has it, spacing the competition out first where there is no room there.
    fn order_for_entering(
        &mut self,
        wanted: i64,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<i64, CompetitionError> {
        let Some(holder) = self
            .players()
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

    // The order past the player at `index` in the order the players are in, in the direction
    // given, counting every player, withdrawn or not. By place, since spacing out changes the orders
    // and not the places.
    fn order_past_at(&self, index: usize, direction: Direction) -> Option<i64> {
        let orders: Vec<i64> = self.players().iter().map(|player| player.order()).collect();
        order_past(&orders, index, direction)
    }

    /// That the player `id` is moved a place up or down among those who have not withdrawn: just
    /// before the one above, or just after the one below. Moving the first up or the last down
    /// records nothing.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, and `CompetitionPlayer.Withdrawn` for a withdrawn player.
    pub fn move_player(
        &mut self,
        id: &CompetitionPlayerId,
        direction: Direction,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        self.player_found(id)?.ensure_movable()?;
        let playing: Vec<CompetitionPlayerId> = self
            .players()
            .iter()
            .filter(|player| !player.withdrawn())
            .map(|player| player.id().clone())
            .collect();
        let Some(place) = playing.iter().position(|each| each == id) else {
            return Ok(());
        };
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| playing.get(index).cloned());
        let Some(passed) = passed else {
            return Ok(());
        };
        let past = self
            .players()
            .iter()
            .position(|player| player.id() == &passed)
            .expect("the player passed is one of the players");
        let to = match self.order_past_at(past, direction) {
            Some(to) => to,
            None => {
                self.space_out(by, at)?;
                self.order_past_at(past, direction)
                    .expect("spaced out, there is room to move into")
            }
        };
        self.record(Event::CompetitionPlayerMoved(CompetitionPlayerMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(to),
        }))
    }

    /// That the player `id` withdraws: they stay in the competition with their games, and are put
    /// last. In a knockout they keep their place.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`. Withdrawing one who has withdrawn records nothing.
    pub fn withdraw_player(
        &mut self,
        id: &CompetitionPlayerId,
        told: CompetitionType,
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
        ))
    }

    /// That the withdrawal of the player `id` is reversed. One who has not withdrawn is left as
    /// they are.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`.
    pub fn reverse_withdrawal(
        &mut self,
        id: &CompetitionPlayerId,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !self.player_found(id)?.withdrawn() {
            return Ok(());
        }
        self.record(Event::CompetitionPlayerWithdrawalReversed(
            CompetitionPlayerWithdrawalReversed {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
            },
        ))
    }

    /// That the player `id` carries `counts` forward in place of what they carried, so a count left
    /// out is taken away. A knockout has no standings for it to count in.
    ///
    /// # Errors
    ///
    /// `Competition.NoStandings` for a knockout, `Competition.NoSuchPlayer`,
    /// `CompetitionPlayer.Withdrawn` for a withdrawn player, and a carry forward's own refusal.
    pub fn change_carry_forward(
        &mut self,
        id: &CompetitionPlayerId,
        counts: CarryForwardCounts,
        told: CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if told.is_knockout() {
            return Err(CompetitionError::NoStandings);
        }
        let player = self.player_found(id)?;
        let carry_forward = CarryForward::from(counts)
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
            },
        ))
    }

    /// That the player `id`, entered by mistake, is taken out of the competition.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, `CompetitionPlayer.Withdrawn` for a withdrawn player, and
    /// `CompetitionPlayer.HasGames` for one with games in use.
    pub fn remove_player(
        &mut self,
        id: &CompetitionPlayerId,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let player = self.player_found(id)?;
        player.ensure_removable(self.has_games_in_use(id))?;
        self.record(Event::CompetitionPlayerRemoved(CompetitionPlayerRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }))
    }

    /// That the player of the archived tournament player `tournament_player` is taken out of the
    /// competition, withdrawn or not. A tournament player not in it records nothing.
    ///
    /// # Errors
    ///
    /// `CompetitionPlayer.HasGames` for one with games in use.
    pub fn remove_archived_player(
        &mut self,
        tournament_player: &TournamentPlayerId,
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
        self.record(Event::CompetitionPlayerRemoved(CompetitionPlayerRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }))
    }

    /// That the game `id` was played between `winner` and `loser`, who are both the competition's
    /// and have not withdrawn, with the scores given. Its winner must have made more points than its
    /// loser, or as many with a mark where drawn games are not allowed, and a block's match is not
    /// played on once it is decided.
    ///
    /// A test's players are its teams', and are not held here, so a test's games are not checked
    /// for them.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, `CompetitionPlayer.Withdrawn` for a player who has withdrawn, the
    /// winner's before the loser's, `Game.SamePlayer` where the winner is the loser,
    /// `Game.WinnerNotAhead`, and `Competition.MatchDecided` where the
    /// block's match is decided.
    #[allow(clippy::too_many_arguments)]
    pub fn add_game(
        &mut self,
        id: &GameId,
        winner: &CompetitionPlayerId,
        loser: &CompetitionPlayerId,
        scores: (Score, Score),
        told: CompetitionType,
        draws_allowed: bool,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if told != CompetitionType::Test {
            self.player_found(winner)?.ensure_movable()?;
            self.player_found(loser)?.ensure_movable()?;
        }
        if winner == loser {
            return Err(CompetitionError::SamePlayer);
        }
        let (winner_score, loser_score) = &scores;
        let fewer = loser_score.is_more_than(winner_score);
        let level = !winner_score.is_more_than(loser_score);
        if fewer || (level && !winner_score.marked() && !draws_allowed) {
            return Err(CompetitionError::WinnerNotAhead);
        }
        if let CompetitionType::Block { best_of, rounds } = told {
            self.ensure_block_match_undecided(winner, loser, best_of, rounds)?;
        }
        self.record(Event::CompetitionGameAdded(CompetitionGameAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
            winner_id: winner.to_string(),
            winner_score: winner_score.to_string(),
            loser_id: loser.to_string(),
            loser_score: loser_score.to_string(),
            winner_marked: winner_score.marked(),
        }))
    }

    // Refused where the two players have as many decided matches in the block as it has rounds,
    // counting only the games that count, in the order they were added.
    fn ensure_block_match_undecided(
        &self,
        winner: &CompetitionPlayerId,
        loser: &CompetitionPlayerId,
        best_of: u64,
        rounds: u64,
    ) -> Result<(), CompetitionError> {
        // A block whose matches are the best of 1 is played in rounds, each game a match of its own.
        if best_of == 1 {
            return Ok(());
        }
        let between: Vec<&Game> = self
            .root
            .state()
            .games
            .iter()
            .filter(|game| !game.archived() && !game.withdrawn())
            .filter(|game| {
                (game.winner() == winner && game.loser() == loser)
                    || (game.winner() == loser && game.loser() == winner)
            })
            .collect();
        let decided = matches_between(&between, best_of)
            .iter()
            .filter(|(_, decided)| *decided)
            .count();
        if decided as u64 >= rounds {
            return Err(CompetitionError::MatchDecided);
        }
        Ok(())
    }

    /// That the game `id` is archived, so that it counts for nothing.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`. Archiving one that is archived records nothing.
    pub fn archive_game(
        &mut self,
        id: &GameId,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let game = self.game_found(id)?;
        if game.archived() {
            return Ok(());
        }
        self.record(Event::CompetitionGameArchived(CompetitionGameArchived {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
        }))
    }

    /// That the game `id` is withdrawn, so that it counts for nothing, as a block's or a Swiss's.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`, `Competition.NotABlockOrSwiss` for a knockout's or a test's game,
    /// `Game.Archived` for an archived one, and `CompetitionPlayer.Withdrawn` where either of its
    /// players has withdrawn. Withdrawing one that is withdrawn records nothing.
    pub fn withdraw_game(
        &mut self,
        id: &GameId,
        told: CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let game = self.game_found(id)?;
        if !told.is_block_or_swiss() {
            return Err(CompetitionError::NotABlockOrSwiss);
        }
        if game.archived() {
            return Err(CompetitionError::GameArchived);
        }
        if game.withdrawn() {
            return Ok(());
        }
        for player in [game.winner(), game.loser()] {
            if self
                .player(player)
                .is_some_and(CompetitionPlayer::withdrawn)
            {
                return Err(CompetitionError::Player(CompetitionPlayerError::Withdrawn));
            }
        }
        self.record(Event::CompetitionGameWithdrawn(CompetitionGameWithdrawn {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
        }))
    }

    fn game_found(&self, id: &GameId) -> Result<&Game, CompetitionError> {
        self.root
            .state()
            .games
            .iter()
            .find(|game| game.id() == id)
            .ok_or(CompetitionError::NoSuchGame)
    }
}
