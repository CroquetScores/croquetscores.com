//! One of a tournament's competitions, and the players and games in it. Kept as a stream of its
//! own, under the id the tournament gave it, so that a competition's games are not read with every
//! page of the tournament.

mod competition_type;
mod error;
mod game;
mod games;
mod id;
mod knockout_play;
mod losers;
mod player;
mod player_id;
mod players;
mod state;
pub mod value_objects;

pub use competition_type::{CompetitionType, TestPlayer};
pub use error::CompetitionError;
pub use game::{Game, GameId, GameKind};
pub use id::{CompetitionId, CompetitionKind};
pub use knockout_play::{Match, Side, is_player, knockout_play, losers_of_round, order_of_place};
pub use player::{CompetitionPlayer, CompetitionPlayerError};
pub use player_id::{CompetitionPlayerId, CompetitionPlayerKind};
pub use state::CompetitionState;

use crate::aggregate_root::AggregateRoot;
use crate::events::Event;
use crate::tournaments::orders::order_after;

/// One of a tournament's competitions, with its players, byes and games.
#[derive(Debug)]
pub struct Competition {
    root: AggregateRoot<CompetitionState>,
}

// A competition loaded as any aggregate is, so that whatever keeps them keeps competitions too.
impl From<AggregateRoot<CompetitionState>> for Competition {
    fn from(root: AggregateRoot<CompetitionState>) -> Self {
        Self { root }
    }
}

// Handed back to whatever keeps aggregates, so that what it recorded can be kept.
impl From<Competition> for AggregateRoot<CompetitionState> {
    fn from(competition: Competition) -> Self {
        competition.root
    }
}

impl Competition {
    /// The competition `events` leave, with no players or games where there are none.
    ///
    /// # Errors
    ///
    /// `Competition.Unreadable` where an event says something a competition cannot be made from.
    ///
    /// # Panics
    ///
    /// Never in practice: see `apply`, on [`CompetitionState`].
    pub fn from_stream(id: CompetitionId, events: &[Event]) -> Result<Self, CompetitionError> {
        Ok(Self {
            root: AggregateRoot::rebuilt_from(id, CompetitionState::default(), events)?,
        })
    }

    /// Its players, the withdrawn among them, lowest order first. Byes are not among them.
    #[must_use]
    pub fn players(&self) -> Vec<&CompetitionPlayer> {
        let mut players: Vec<&CompetitionPlayer> = self.root.state().players.iter().collect();
        players.sort_by_key(|player| player.order());
        players
    }

    /// The orders of a knockout's byes, lowest first.
    #[must_use]
    pub fn bye_orders(&self) -> Vec<i64> {
        let mut orders = self.root.state().byes.clone();
        orders.sort_unstable();
        orders
    }

    /// Its players and byes, lowest order first.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id.
    #[must_use]
    pub fn all_players(&self) -> Vec<CompetitionPlayer> {
        self.root.state().all_players()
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
    pub fn counts_for_nothing(&self, game: &Game, told: &CompetitionType) -> bool {
        let withdrawn =
            |id: &CompetitionPlayerId| self.player(id).is_some_and(CompetitionPlayer::withdrawn);
        game.archived()
            || game.withdrawn()
            || (told.is_block_or_swiss() && (withdrawn(game.winner()) || withdrawn(game.loser())))
    }

    /// The order after every player and bye there is, withdrawn ones counted, so that no order is
    /// given twice.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id. Nor where `order_after` does, and it
    /// says why it does not.
    #[must_use]
    pub fn order_after_every_player(&self) -> i64 {
        order_after(self.all_players().iter().map(CompetitionPlayer::order))
    }

    /// Every match of a knockout, round by round, as the games that count have played it out. Empty
    /// for anything that is not a knockout.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id, and a match is decided by its games
    /// only once both its sides are players.
    #[must_use]
    pub fn knockout_matches(&self, told: &CompetitionType) -> Vec<Match> {
        match told.draw() {
            Some(draw) => self.root.state().play(draw, told.is_losers()),
            None => Vec::new(),
        }
    }

    /// Who the player `id` is drawn against now in a knockout: the other player of their match, while
    /// that match is not decided. Nobody where they wait on a bye or a match, or are out.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id, and a match is decided by its games
    /// only once both its sides are players.
    #[must_use]
    pub fn drawn_against(
        &self,
        id: &CompetitionPlayerId,
        told: &CompetitionType,
    ) -> Option<CompetitionPlayerId> {
        let play = self.knockout_matches(told);
        let waiting = play.iter().find(|found| {
            matches!(found.winner, Side::NotYetKnown)
                && found.sides.iter().any(|side| is_player(side, id))
        })?;
        match waiting.sides.iter().find(|side| !is_player(side, id)) {
            Some(Side::Player(other)) => Some(other.id().clone()),
            _ => None,
        }
    }

    /// Who lost each match of `round` of a knockout, the first round being 0, in the order of the
    /// draw.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id, and a match is decided by its games
    /// only once both its sides are players.
    #[must_use]
    pub fn losers_of_round(&self, round: usize, told: &CompetitionType) -> Vec<Side> {
        losers_of_round(&self.knockout_matches(told), round)
    }

    /// Whatever has been recorded since the competition was rebuilt, and so is not yet kept.
    #[must_use]
    pub fn recorded(&self) -> &[Event] {
        self.root.recorded()
    }

    /// Hands over what has been recorded, so that it can be kept.
    pub fn hand_over(&mut self) -> Vec<Event> {
        self.root.hand_over()
    }

    fn record(&mut self, event: Event) {
        self.root.record(event);
    }

    fn player_found(
        &self,
        id: &CompetitionPlayerId,
    ) -> Result<&CompetitionPlayer, CompetitionError> {
        self.player(id).ok_or(CompetitionError::NoSuchPlayer)
    }

    fn game_found(&self, id: &GameId) -> Result<&Game, CompetitionError> {
        self.root
            .state()
            .games
            .iter()
            .find(|game| game.id() == id)
            .ok_or(CompetitionError::NoSuchGame)
    }

    fn counting_games(&self) -> Vec<Game> {
        self.root.state().counting()
    }
}
