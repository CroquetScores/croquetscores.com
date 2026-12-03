//! The standings of a block, worked out of what the games read model keeps of it: each player's
//! entry, the games played, and what the block is played as. How its players are placed is
//! `placings_of_block.rs`'s, which this feeds.

use std::collections::HashMap;

use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::validation::Code;

use crate::failure::Failure;
use crate::operations::tournaments::competition_games::{EntryKept, GameKept};
use crate::operations::tournaments::placings_of_block::{
    DecidedMatch, Placing, PlayerToPlace, place_players,
};

/// One player's line of a block's standings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The id the block gives the player, which its games name them by.
    pub entry_id: String,
    /// Matches won, with what they carry forward.
    pub matches_won: i64,
    /// Matches lost, the same way.
    pub matches_lost: i64,
    /// Games won, the same way.
    pub games_won: i64,
    /// Games won less games lost, the same way.
    pub net_games: i64,
    /// Points scored less points scored against, the same way.
    pub net_hoops: i64,
    /// Their place, or nothing where they have none.
    pub placing: Option<Placing>,
}

/// A block's standings: its players ranked, best first, and whether any are level on the share of
/// matches they have won.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StandingsOfBlock {
    /// Every player, those who cannot be told apart in the block's order, the withdrawn last
    /// once anything has been played: before then, every player in the block's order.
    pub ranked: Vec<Standing>,
    /// Whether any two players who have not withdrawn are level on the share of their decided
    /// matches they have won.
    pub level_on_matches_won: bool,
}

// The points of a score as it was typed: the digits it begins with.
fn points_of(typed: &str) -> Result<i64, Failure> {
    let points = Score::kept(typed, false)
        .map_err(|failure| failure.code().as_str())?
        .points();
    Ok(i64::try_from(points)?)
}

// The margin by which `id` won `game`, or lost it as a negative.
fn margin_of(game: &GameKept, id: &str) -> Result<i64, Failure> {
    let margin = points_of(&game.winner_score)? - points_of(&game.loser_score)?;
    Ok(if game.winner == id { margin } else { -margin })
}

// Whether the games of a match so far decide it: it has every game it is the best of, or one of its
// two players has won more than the other can catch up with in the games left. A drawn game is
// played, but won by neither.
fn is_decided(played: &[&GameKept], best_of: u32) -> bool {
    let Some(first) = played.first() else {
        return false;
    };
    let won = |player: &str| {
        played
            .iter()
            .filter(|game| !game.drawn && game.winner == player)
            .count()
    };
    let left = (best_of as usize).saturating_sub(played.len());
    let ahead = won(&first.winner);
    let behind = won(&first.loser);
    left == 0 || ahead > behind + left || behind > ahead + left
}

// The matches among `games` that somebody won, each with its winner and its loser. Each pair's
// games, in the order they were added, are cut into matches as the competition cuts them, so that
// two players of a block played in rounds, or the best of 1, play a match in each. A match is won
// by whoever wins more than half the games it is the best of: so a match not yet decided, or shared
// in a best of an even number, is won by neither.
fn decided_matches_of(games: &[&GameKept], best_of: u32) -> Vec<DecidedMatch> {
    let mut pairs: Vec<((&str, &str), Vec<&GameKept>)> = Vec::new();
    for game in games {
        let pair = if game.winner < game.loser {
            (game.winner.as_str(), game.loser.as_str())
        } else {
            (game.loser.as_str(), game.winner.as_str())
        };
        match pairs.iter_mut().find(|(each, _)| *each == pair) {
            Some((_, theirs)) => theirs.push(game),
            None => pairs.push((pair, vec![game])),
        }
    }
    let mut decided = Vec::new();
    for (_, theirs) in pairs {
        let mut current: Vec<&GameKept> = Vec::new();
        let mut matches = Vec::new();
        for game in theirs {
            current.push(game);
            if is_decided(&current, best_of) {
                matches.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            matches.push(current);
        }
        for games in matches {
            let Some(first) = games.first() else {
                continue;
            };
            let wins = |id: &str| {
                games
                    .iter()
                    .filter(|game| !game.drawn && game.winner == id)
                    .count()
            };
            let (one, other) = (&first.winner, &first.loser);
            if wins(one) * 2 > best_of as usize {
                decided.push(DecidedMatch {
                    winner: one.clone(),
                    loser: other.clone(),
                });
            } else if wins(other) * 2 > best_of as usize {
                decided.push(DecidedMatch {
                    winner: other.clone(),
                    loser: one.clone(),
                });
            }
        }
    }
    decided
}

/// The standings of a block whose `entries`, in its order, played `games`, in the order they were
/// added, as the best of `best_of` with `tie_break`. A game counts where it is neither archived nor
/// withdrawn and neither of its players has withdrawn, since a player who left partway met some of
/// the others and not the rest; and what a withdrawn player carries forward goes with them.
///
/// # Errors
///
/// A score kept that does not begin with its points.
pub fn stand_block(
    entries: &[EntryKept],
    games: &[GameKept],
    best_of: u32,
    tie_break: TieBreak,
) -> Result<StandingsOfBlock, Failure> {
    let withdrawn: Vec<&str> = entries
        .iter()
        .filter(|entry| entry.withdrawn)
        .map(|entry| entry.id.as_str())
        .collect();
    let counting: Vec<&GameKept> = games
        .iter()
        .filter(|game| {
            !game.archived
                && !game.withdrawn
                && !withdrawn.contains(&game.winner.as_str())
                && !withdrawn.contains(&game.loser.as_str())
        })
        .collect();
    let matches = decided_matches_of(&counting, best_of);
    let mut totals = Vec::with_capacity(entries.len());
    let mut games_won = HashMap::new();
    for entry in entries {
        let carried = if entry.withdrawn {
            Default::default()
        } else {
            entry.carried
        };
        let theirs: Vec<&&GameKept> = counting
            .iter()
            .filter(|game| game.winner == entry.id || game.loser == entry.id)
            .collect();
        let won = theirs
            .iter()
            .filter(|game| !game.drawn && game.winner == entry.id)
            .count() as i64;
        let lost = theirs
            .iter()
            .filter(|game| !game.drawn && game.loser == entry.id)
            .count() as i64;
        let mut margins = 0;
        for game in &theirs {
            margins += margin_of(game, &entry.id)?;
        }
        games_won.insert(entry.id.as_str(), won + carried.game_wins);
        totals.push(PlayerToPlace {
            id: entry.id.clone(),
            withdrawn: entry.withdrawn,
            matches_won: matches
                .iter()
                .filter(|decided| decided.winner == entry.id)
                .count() as i64
                + carried.match_wins,
            matches_lost: matches
                .iter()
                .filter(|decided| decided.loser == entry.id)
                .count() as i64
                + carried.match_losses,
            net_games: won - lost + carried.game_wins - carried.game_losses,
            net_hoops: margins + carried.hoops_for - carried.hoops_against,
        });
    }
    let placed = place_players(&totals, &matches, tie_break, best_of);
    let ranked = placed
        .ranked
        .iter()
        .filter_map(|id| totals.iter().find(|total| total.id == *id))
        .map(|total| Standing {
            entry_id: total.id.clone(),
            matches_won: total.matches_won,
            matches_lost: total.matches_lost,
            games_won: games_won
                .get(total.id.as_str())
                .copied()
                .unwrap_or_default(),
            net_games: total.net_games,
            net_hoops: total.net_hoops,
            placing: placed.placings.get(&total.id).copied(),
        })
        .collect();
    Ok(StandingsOfBlock {
        ranked,
        level_on_matches_won: placed.level_on_matches_won,
    })
}
