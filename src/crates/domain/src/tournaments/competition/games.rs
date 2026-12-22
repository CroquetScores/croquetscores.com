//! A competition's games, added, archived, moved, restored, corrected and withdrawn, and the
//! matches they make between two players.

use super::competition_type::CompetitionType;
use super::error::CompetitionError;
use super::value_objects::score::Score;
use super::{
    Competition, CompetitionPlayer, CompetitionPlayerError, CompetitionPlayerId, Game, GameId,
    Match, Side, is_player,
};
use crate::accounts::account::AccountId;
use crate::events::{
    CompetitionGameAdded, CompetitionGameArchived, CompetitionGameCorrected, CompetitionGameMoved,
    CompetitionGameRestored, CompetitionGameWithdrawalReversed, CompetitionGameWithdrawn, Event,
};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::orders::Direction;
use crate::tournaments::team::TeamId;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;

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

impl Competition {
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
