//! One of a tournament's competitions, and the players and games in it. Kept as a stream of its
//! own, under the id the tournament gave it, so that a competition's games are not read with every
//! page of the tournament.

mod game;
mod id;
mod knockout_play;
mod player;
mod player_id;
pub mod value_objects;

pub use game::{Game, GameId, GameKind};
pub use id::{CompetitionId, CompetitionKind};
pub use knockout_play::{Match, Side, is_player, knockout_play, losers_of_round, order_of_place};
pub use player::{CompetitionPlayer, CompetitionPlayerError};
pub use player_id::{CompetitionPlayerId, CompetitionPlayerKind};

use crate::accounts::account::AccountId;
use crate::aggregate_root::{AggregateRoot, State};
use crate::events::{
    CompetitionByeMoved, CompetitionByeRemoved, CompetitionGameAdded, CompetitionGameArchived,
    CompetitionGameCorrected, CompetitionGameMoved, CompetitionGameRestored,
    CompetitionGameWithdrawalReversed, CompetitionGameWithdrawn,
    CompetitionPlayerCarryForwardChanged, CompetitionPlayerEntered, CompetitionPlayerMoved,
    CompetitionPlayerRemoved, CompetitionPlayerWithdrawalReversed, CompetitionPlayerWithdrawn,
    CompetitionPlayersSpacedOut, Event, Number,
};
use crate::id::IdError;
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::orders::{Direction, ORDER_STEP, check_order, order_after, order_past};
use crate::tournaments::team::TeamId;
use crate::tournaments::team_player::TeamPlayerId;
use crate::tournaments::tournament_player::TournamentPlayerId;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::validation::Code;
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;
use value_objects::carry_forward::{CarryForward, CarryForwardCount, CarryForwardCounts};
use value_objects::score::Score;

/// What kind of competition it is, as the tournament tells it: whatever asks says it, since the
/// tournament keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// A knockout, drawn as it says, and, where `losers` is set, taking its players as the losers of
    /// the rounds of another knockout.
    Knockout {
        /// Its draw.
        draw: KnockoutDraw,
        /// Whether its players are the losers of another knockout's rounds.
        losers: bool,
    },
    /// A test, between two teams, whose games are between a player of each. Its players are its
    /// teams' and are not entered in it, so they are told of here, with the team each plays for.
    Test {
        /// The first of its two teams.
        first_team: TeamId,
        /// The second of its two teams.
        second_team: TeamId,
        /// How many games a match of the test is the best of.
        best_of: u64,
        /// How many matches the test is expected to have, which it may not start more of.
        expected_matches: u64,
        /// Its teams' players.
        players: Vec<TestPlayer>,
    },
}

/// A player of one of a test's teams, as the tournament tells the test they are. A game in the test is
/// between two of them, known in it by the id given here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestPlayer {
    /// The id the player is known by in the test's games.
    pub id: CompetitionPlayerId,
    /// The team the player plays for.
    pub team: TeamId,
    /// Whether the player is archived, and so out of the way.
    pub archived: bool,
}

impl CompetitionType {
    /// Whether it is a test, whose players the competition is told of, not keeps.
    #[must_use]
    pub fn is_test(&self) -> bool {
        matches!(self, Self::Test { .. })
    }

    /// The two kinds whose standings a withdrawn player's games are taken out of.
    #[must_use]
    pub fn is_block_or_swiss(&self) -> bool {
        matches!(self, Self::Block { .. } | Self::Swiss)
    }

    /// The kind whose withdrawn players' games still count, since its matches are played out from them.
    #[must_use]
    pub fn is_knockout(&self) -> bool {
        matches!(self, Self::Knockout { .. })
    }

    fn draw(&self) -> Option<&KnockoutDraw> {
        match self {
            Self::Knockout { draw, .. } => Some(draw),
            _ => None,
        }
    }

    fn is_losers(&self) -> bool {
        matches!(self, Self::Knockout { losers: true, .. })
    }
}

/// Why a competition refuses what it is asked, or cannot be made from what was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionError {
    /// A player's own rule was broken.
    Player(CompetitionPlayerError),
    /// The tournament player is already in the competition.
    PlayerAlreadyEntered,
    /// The competition has no such player, or no such bye.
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
    /// The winner made fewer points than the loser, or as many without a mark where drawn games are
    /// not allowed.
    WinnerNotAhead,
    /// The loser's score is marked as the winner's, which a game does not say.
    LoserMarked,
    /// The two players of a test's game play for the same team, and a game is between two teams.
    SameTeam,
    /// The test has started as many matches as it is expected to have, and the two players have not met.
    ExpectedMatchesReached,
    /// A test's player who is archived is out of the way, and plays no game.
    TeamPlayerArchived,
    /// A correction would make a won game drawn, or a drawn game won.
    ResultChanged,
    /// Only a test's games are moved, since a block's, a knockout's and a Swiss's are played in an order
    /// that decides them.
    NotATest,
    /// The winner and the loser are the same player, who cannot play themselves.
    SamePlayer,
    /// A bye is entered somewhere other than a knockout.
    ByeOutsideKnockout,
    /// The knockout's draw has a game in use, so its players and byes cannot change.
    DrawFixed,
    /// Every place in the knockout's draw is filled.
    DrawFull,
    /// The knockout's draw is not yet filled with players and byes, so no game can be played in it.
    DrawNotFilled,
    /// The two players are not drawn to play each other in the knockout.
    NotDrawnToMeet,
    /// The players of a losers knockout are the losers of the round it takes them from.
    PlayersSetAutomatically,
    /// The draw, or the competition's order, has no such place.
    NoSuchPlace,
    /// Only a losers knockout takes its players from another knockout.
    NotALosersKnockout,
    /// The winner of the game's match has played on in a later round, or the change would leave a
    /// game counted by nobody.
    WinnerHasPlayedOn,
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
    /// The code of the refusal. Every code is written into the program, so that one can be held
    /// after the refusal is gone, as a rule broken is.
    #[must_use]
    pub fn code(&self) -> &'static str {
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
            Self::LoserMarked => "Game.LoserMarked",
            Self::SameTeam => "Competition.SameTeam",
            Self::ExpectedMatchesReached => "Competition.ExpectedMatchesReached",
            Self::TeamPlayerArchived => "TeamPlayer.Archived",
            Self::ResultChanged => "Game.ResultChanged",
            Self::NotATest => "Competition.NotATest",
            Self::SamePlayer => "Game.SamePlayer",
            Self::ByeOutsideKnockout => "Competition.ByeOutsideKnockout",
            Self::DrawFixed => "Competition.DrawFixed",
            Self::DrawFull => "Competition.DrawFull",
            Self::DrawNotFilled => "Competition.DrawNotFilled",
            Self::NotDrawnToMeet => "Competition.NotDrawnToMeet",
            Self::PlayersSetAutomatically => "Competition.PlayersSetAutomatically",
            Self::NoSuchPlace => "Competition.NoSuchPlace",
            Self::NotALosersKnockout => "Competition.NotALosersKnockout",
            Self::WinnerHasPlayedOn => "Competition.WinnerHasPlayedOn",
            Self::CarryForward(code) | Self::Score(code) => code,
            Self::Unreadable { .. } => "Competition.Unreadable",
        }
    }
}

impl fmt::Display for CompetitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CompetitionError {}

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

// Whether a game's players and scores can be a game at all: its players are not the same, and its
// winner has made more points than its loser, or as many with a mark where drawn games are allowed.
fn ensure_scores_fit(
    winner: &CompetitionPlayerId,
    loser: &CompetitionPlayerId,
    scores: (&Score, &Score),
    draws: bool,
) -> Result<(), CompetitionError> {
    if winner == loser {
        return Err(CompetitionError::SamePlayer);
    }
    let (winner_score, loser_score) = scores;
    // A mark on the loser's score would say it is the winner's, so it is refused before the points are asked.
    if loser_score.marked() {
        return Err(CompetitionError::LoserMarked);
    }
    let fewer = loser_score.is_more_than(winner_score);
    let level = !winner_score.is_more_than(loser_score);
    if fewer || (level && !winner_score.marked() && !draws) {
        return Err(CompetitionError::WinnerNotAhead);
    }
    Ok(())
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
    players: Vec<CompetitionPlayer>,
    // A knockout's byes, by their orders: every bye has the same id, so its order is what tells one
    // from another.
    byes: Vec<i64>,
    games: Vec<Game>,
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
    fn all_players(&self) -> Vec<CompetitionPlayer> {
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
    fn counting(&self) -> Vec<Game> {
        self.games
            .iter()
            .filter(|game| !game.archived() && !game.withdrawn())
            .cloned()
            .collect()
    }

    // The matches of a knockout with `draw` as these players and games play it out.
    fn play(&self, draw: &KnockoutDraw, losers: bool) -> Vec<Match> {
        self.play_excluding(draw, losers, None)
    }

    // The matches as they would be were the game `without` not counting.
    fn play_excluding(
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
    fn leaves_games_behind(&self, draw: &KnockoutDraw, losers: bool) -> bool {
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
    fn neighbour_in_use(&self, id: &GameId, up: bool) -> Option<usize> {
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
    fn with_withdrawal_reversed(&self, id: &CompetitionPlayerId) -> Self {
        let mut next = self.clone();
        next.reverse_withdrawal_in_place(id);
        next
    }

    // The state as it would be with the game `id` archived, for looking ahead before it is kept.
    fn with_game_archived(&self, id: &GameId) -> Self {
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

    /// That the game `id` was played between `winner` and `loser`, with the scores given. Its winner
    /// must have made more points than its loser, or as many with a mark where drawn games are allowed
    /// (which a knockout never has). A block's match, or a knockout's, is not played on once it is
    /// decided, and a knockout's players must be drawn to meet in it.
    ///
    /// A test's players are its teams', and are not held here, so a test's games are not checked for
    /// them.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchPlayer`, `CompetitionPlayer.Withdrawn` for a player who has withdrawn (the
    /// winner's before the loser's), `Game.SamePlayer`, `Game.WinnerNotAhead`,
    /// `Competition.DrawNotFilled`, `Competition.NotDrawnToMeet` and `Competition.MatchDecided`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
    pub fn add_game(
        &mut self,
        id: &GameId,
        winner: &CompetitionPlayerId,
        loser: &CompetitionPlayerId,
        scores: &(Score, Score),
        told: &CompetitionType,
        draws_allowed: bool,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        self.ensure_both_playing(winner, loser, told)?;
        let (winner_score, loser_score) = scores;
        ensure_scores_fit(
            winner,
            loser,
            (winner_score, loser_score),
            draws_allowed && !told.is_knockout(),
        )?;
        self.ensure_item_counts(winner, loser, told, None)?;
        self.record(Event::CompetitionGameAdded(CompetitionGameAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
            winner_id: winner.to_string(),
            winner_score: winner_score.to_string(),
            loser_id: loser.to_string(),
            loser_score: loser_score.to_string(),
            winner_marked: winner_score.marked(),
        }));
        Ok(())
    }

    // Whether a game between the two players can be part of its competition as it stands: in a block,
    // whether their match is undecided; in a knockout, whether they are drawn to meet in one that is
    // not yet decided, once the draw is filled. `without` is a game that does not count for this, the
    // game itself when it is being corrected.
    fn ensure_item_counts(
        &self,
        winner: &CompetitionPlayerId,
        loser: &CompetitionPlayerId,
        told: &CompetitionType,
        without: Option<&GameId>,
    ) -> Result<(), CompetitionError> {
        match told {
            CompetitionType::Block { best_of, rounds } => {
                // A block whose matches are the best of 1 is played in rounds, each game a match of
                // its own.
                if *best_of == 1 {
                    return Ok(());
                }
                let counting: Vec<Game> = self
                    .counting_games()
                    .into_iter()
                    .filter(|game| Some(game.id()) != without)
                    .collect();
                let between: Vec<&Game> = counting
                    .iter()
                    .filter(|game| {
                        (game.winner() == winner && game.loser() == loser)
                            || (game.winner() == loser && game.loser() == winner)
                    })
                    .collect();
                let decided = matches_between(&between, *best_of)
                    .iter()
                    .filter(|(_, decided)| *decided)
                    .count();
                if decided as u64 >= *rounds {
                    return Err(CompetitionError::MatchDecided);
                }
                Ok(())
            }
            CompetitionType::Knockout { draw, losers } => {
                if !losers && self.all_players().len() as u64 != draw.places() {
                    return Err(CompetitionError::DrawNotFilled);
                }
                let play = self.root.state().play_excluding(draw, *losers, without);
                let theirs = play.iter().find(|found| {
                    found.sides.iter().any(|side| is_player(side, winner))
                        && found.sides.iter().any(|side| is_player(side, loser))
                });
                match theirs {
                    None => Err(CompetitionError::NotDrawnToMeet),
                    Some(found) if !matches!(found.winner, Side::NotYetKnown) => {
                        Err(CompetitionError::MatchDecided)
                    }
                    Some(_) => Ok(()),
                }
            }
            CompetitionType::Test {
                best_of,
                expected_matches,
                ..
            } => {
                let counting: Vec<Game> = self
                    .counting_games()
                    .into_iter()
                    .filter(|game| Some(game.id()) != without)
                    .collect();
                let between: Vec<&Game> = counting
                    .iter()
                    .filter(|game| {
                        (game.winner() == winner && game.loser() == loser)
                            || (game.winner() == loser && game.loser() == winner)
                    })
                    .collect();
                // A test is one match between each pair of its players, decided as a block's is.
                let decided = matches_between(&between, *best_of)
                    .iter()
                    .filter(|(_, decided)| *decided)
                    .count();
                if decided >= 1 {
                    return Err(CompetitionError::MatchDecided);
                }
                // A match is started once its two players have a game that counts; the two who have not
                // met may start one only while the test expects more.
                if between.is_empty() {
                    let started: std::collections::HashSet<(String, String)> = counting
                        .iter()
                        .map(|game| {
                            let (one, other) =
                                (game.winner().to_string(), game.loser().to_string());
                            if one <= other {
                                (one, other)
                            } else {
                                (other, one)
                            }
                        })
                        .collect();
                    if started.len() as u64 >= *expected_matches {
                        return Err(CompetitionError::ExpectedMatchesReached);
                    }
                }
                Ok(())
            }
            CompetitionType::Swiss => Ok(()),
        }
    }

    /// That the game `id` is archived, so that it counts for nothing. A knockout's game is refused
    /// where the winner of its match has played on, or where setting it aside would leave another game
    /// counted by nobody.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`, and `Competition.WinnerHasPlayedOn`. Archiving one that is archived
    /// records nothing.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    pub fn archive_game(
        &mut self,
        id: &GameId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let game = self.game_found(id)?;
        if game.archived() {
            return Ok(());
        }
        if told
            .draw()
            .is_some_and(|draw| self.held_by_playing_on(id, draw, told.is_losers()))
        {
            return Err(CompetitionError::WinnerHasPlayedOn);
        }
        self.record(Event::CompetitionGameArchived(CompetitionGameArchived {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
        }));
        Ok(())
    }

    /// Whether the game `id` could be archived now: not held by the play after it in a knockout,
    /// as archiving it would say, and not archived already, since archiving it again would do
    /// nothing. For a list that offers to archive a score, so that it offers it only where
    /// archiving would be done. Not so of a game the competition does not have.
    ///
    /// # Panics
    ///
    /// Never in practice: the bye's id is written as an id, and a match is decided by its games
    /// only once both its sides are players.
    #[must_use]
    pub fn can_be_archived(&self, id: &GameId, told: &CompetitionType) -> bool {
        self.game_found(id).is_ok_and(|game| {
            !game.archived()
                && !told
                    .draw()
                    .is_some_and(|draw| self.held_by_playing_on(id, draw, told.is_losers()))
        })
    }

    /// Whether the game `id` could be corrected to other players now: not archived, and not held by
    /// the play after it in a knockout, as correcting it would say. Whether the two named could
    /// take its place is for the correction to say once they are named. Not so of a game the
    /// competition does not have.
    ///
    /// # Panics
    ///
    /// Never in practice, as `can_be_archived` says.
    #[must_use]
    pub fn players_can_be_changed(&self, id: &GameId, told: &CompetitionType) -> bool {
        // The same two refusals as archiving's, asked here in their own name so that one can
        // change without the other being taken with it.
        self.game_found(id).is_ok_and(|game| {
            !game.archived()
                && !told
                    .draw()
                    .is_some_and(|draw| self.held_by_playing_on(id, draw, told.is_losers()))
        })
    }

    // Whether the game `id` is held by the play after it: its match's winner has played on in a later
    // round, or setting it aside would leave another game counted by nobody.
    fn held_by_playing_on(&self, id: &GameId, draw: &KnockoutDraw, losers: bool) -> bool {
        let state = self.root.state();
        let play = state.play(draw, losers);
        let found = play
            .iter()
            .find(|found| found.games.iter().any(|game| game.id() == id));
        if let Some(Match {
            round,
            winner: Side::Player(winner),
            ..
        }) = found
        {
            let played_on = play.iter().any(|later| {
                later.round > *round && later.games.iter().any(|game| game.involves(winner.id()))
            });
            if played_on {
                return true;
            }
        }
        state
            .with_game_archived(id)
            .leaves_games_behind(draw, losers)
    }

    // The players of a game are the competition's and playing, unless it is a test's, whose players
    // are not held here.
    fn ensure_both_playing(
        &self,
        winner: &CompetitionPlayerId,
        loser: &CompetitionPlayerId,
        told: &CompetitionType,
    ) -> Result<(), CompetitionError> {
        let CompetitionType::Test {
            first_team,
            second_team,
            players,
            ..
        } = told
        else {
            self.player_found(winner)?.ensure_movable()?;
            self.player_found(loser)?.ensure_movable()?;
            return Ok(());
        };
        // A test's players are its teams', as the tournament tells them: each must play for one of the
        // two teams, and not be archived, and the two must play for different teams.
        let team_of = |id: &CompetitionPlayerId| -> Result<TeamId, CompetitionError> {
            let found = players
                .iter()
                .find(|player| &player.id == id)
                .filter(|player| &player.team == first_team || &player.team == second_team)
                .ok_or(CompetitionError::NoSuchPlayer)?;
            if found.archived {
                return Err(CompetitionError::TeamPlayerArchived);
            }
            Ok(found.team.clone())
        };
        if team_of(winner)? == team_of(loser)? {
            return Err(CompetitionError::SameTeam);
        }
        Ok(())
    }

    /// That the test's game `id` is moved a place
    /// up or down, swapping with the game in use
    /// next to it. An archived game is refused as
    /// the game refuses it, and moving a game with
    /// nowhere to go records nothing. A withdrawn
    /// game is not in use, so it is passed over
    /// silently: it records nothing and is not
    /// refused.
    ///
    /// # Errors
    ///
    /// `Competition.NotATest` for anything but a test's game, `Competition.NoSuchGame`, and `Game.Archived`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn move_game(
        &mut self,
        id: &GameId,
        direction: Direction,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        if !told.is_test() {
            return Err(CompetitionError::NotATest);
        }
        let game = self.game_found(id)?;
        if game.archived() {
            return Err(CompetitionError::GameArchived);
        }
        let up = matches!(direction, Direction::Up);
        if self.root.state().neighbour_in_use(id, up).is_none() {
            return Ok(());
        }
        self.record(Event::CompetitionGameMoved(CompetitionGameMoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            direction: if up { "up" } else { "down" }.to_owned(),
            game_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the archived game `id` counts again, where it could be added now. A game of a player who has
    /// withdrawn comes back withdrawn, asking nothing of its players or its match. Restoring one that is
    /// not archived records nothing.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`, and the refusals adding the game would make.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    pub fn restore_game(
        &mut self,
        id: &GameId,
        told: &CompetitionType,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let game = self.game_found(id)?;
        if !game.archived() {
            return Ok(());
        }
        if !game.withdrawn() {
            let (winner, loser) = (game.winner().clone(), game.loser().clone());
            self.ensure_both_playing(&winner, &loser, told)?;
            self.ensure_item_counts(&winner, &loser, told, None)?;
        }
        self.record(Event::CompetitionGameRestored(CompetitionGameRestored {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the game `id` is corrected to the scores given, and to the players given where there are
    /// some. An archived game is refused; a correction keeps the game's result, and asks of its players
    /// and match what adding the game would ask, the game itself not counting. Correcting a game not
    /// archived to what it is records nothing.
    ///
    /// # Errors
    ///
    /// `Game.Archived`, `Game.SamePlayer`, `Game.WinnerNotAhead`, `Game.ResultChanged`,
    /// `Competition.NoSuchGame`, `Competition.WinnerHasPlayedOn`, `Competition.NoSuchPlayer`,
    /// `CompetitionPlayer.Withdrawn`, `Competition.NotDrawnToMeet`, `Competition.MatchDecided` and
    /// `Competition.DrawNotFilled`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
    pub fn correct_game(
        &mut self,
        id: &GameId,
        scores: &(Score, Score),
        players: Option<(&CompetitionPlayerId, &CompetitionPlayerId)>,
        told: &CompetitionType,
        draws_allowed: bool,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CompetitionError> {
        let game = self.game_found(id)?.clone();
        if game.archived() {
            return Err(CompetitionError::GameArchived);
        }
        let (winner, loser) = match players {
            Some((winner, loser)) => (winner.clone(), loser.clone()),
            None => (game.winner().clone(), game.loser().clone()),
        };
        let changed = &winner != game.winner() || &loser != game.loser();
        ensure_scores_fit(
            &winner,
            &loser,
            (&scores.0, &scores.1),
            draws_allowed && !told.is_knockout(),
        )?;
        let corrected = game.corrected(winner.clone(), loser.clone(), scores.clone());
        if corrected.drawn() != game.drawn() {
            return Err(CompetitionError::ResultChanged);
        }
        if changed {
            if told
                .draw()
                .is_some_and(|draw| self.held_by_playing_on(id, draw, told.is_losers()))
            {
                return Err(CompetitionError::WinnerHasPlayedOn);
            }
            self.ensure_both_playing(&winner, &loser, told)?;
            if !corrected.withdrawn() {
                self.ensure_item_counts(&winner, &loser, told, Some(id))?;
            }
        }
        let same = |one: &Score, other: &Score| {
            one.to_string() == other.to_string() && one.marked() == other.marked()
        };
        if !changed
            && same(corrected.winner_score(), game.winner_score())
            && same(corrected.loser_score(), game.loser_score())
        {
            return Ok(());
        }
        self.record(Event::CompetitionGameCorrected(CompetitionGameCorrected {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
            winner_score: corrected.winner_score().to_string(),
            winner_marked: corrected.winner_score().marked(),
            loser_score: corrected.loser_score().to_string(),
            winner_id: changed.then(|| winner.to_string()),
            loser_id: changed.then(|| loser.to_string()),
        }));
        Ok(())
    }

    /// Whether the game `id` could be withdrawn now, as withdrawing it would say: a block's or a
    /// Swiss's game, not archived, not withdrawn, and neither of whose players has withdrawn. Not so
    /// of a game the competition does not have.
    #[must_use]
    pub fn can_be_withdrawn(&self, id: &GameId, told: &CompetitionType) -> bool {
        told.is_block_or_swiss()
            && self.game_found(id).is_ok_and(|game| {
                !game.archived()
                    && !game.withdrawn()
                    && !self.has_withdrawn(game.winner())
                    && !self.has_withdrawn(game.loser())
            })
    }

    // Whether the player `id` has withdrawn: not so of one the competition does not have, such as
    // a game's player since removed, who has withdrawn from nothing.
    fn has_withdrawn(&self, id: &CompetitionPlayerId) -> bool {
        self.player(id).is_some_and(CompetitionPlayer::withdrawn)
    }

    /// That the game `id` is withdrawn, so that it counts for nothing, as a block's or a Swiss's.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`, `Competition.NotABlockOrSwiss` for a knockout's or a test's game,
    /// `Game.Archived` for an archived one, and `CompetitionPlayer.Withdrawn` where either of its
    /// players has withdrawn. Withdrawing one that is withdrawn records nothing.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply.
    pub fn withdraw_game(
        &mut self,
        id: &GameId,
        told: &CompetitionType,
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
        if self.has_withdrawn(game.winner()) || self.has_withdrawn(game.loser()) {
            return Err(CompetitionError::Player(CompetitionPlayerError::Withdrawn));
        }
        self.record(Event::CompetitionGameWithdrawn(CompetitionGameWithdrawn {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the withdrawn game `id` counts again, where it could be added now: refused as adding it
    /// would be, as restoring an archived game is. Reversing the withdrawal of one that is not
    /// withdrawn records nothing.
    ///
    /// # Errors
    ///
    /// `Competition.NoSuchGame`, `Competition.NotABlockOrSwiss` for a knockout's or a test's game,
    /// `Game.Archived` for an archived one, `Competition.NoSuchPlayer` and
    /// `CompetitionPlayer.Withdrawn` where either of its players is not playing, and
    /// `Competition.MatchDecided` where its match has been decided without it since.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a competition can apply, the bye's id is written
    /// as an id, and a match is decided by its games only once both its sides are players.
    pub fn reverse_game_withdrawal(
        &mut self,
        id: &GameId,
        told: &CompetitionType,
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
        if !game.withdrawn() {
            return Ok(());
        }
        let (winner, loser) = (game.winner().clone(), game.loser().clone());
        self.ensure_both_playing(&winner, &loser, told)?;
        // The game is withdrawn, so it is not among those its match is decided by.
        self.ensure_item_counts(&winner, &loser, told, None)?;
        self.record(Event::CompetitionGameWithdrawalReversed(
            CompetitionGameWithdrawalReversed {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                game_id: id.to_string(),
            },
        ));
        Ok(())
    }
}
