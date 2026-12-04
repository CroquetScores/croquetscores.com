//! What the standings of a block and of a Swiss share: which of their games count, and what a
//! game's scores say of who won it by how much. In one place, as the TypeScript's
//! `standingsToKeep.ts` has them, so that a change made for one kind of competition is seen to be
//! made for both.

use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::validation::Code;

use crate::failure::Failure;
use crate::operations::tournaments::competition_games::{EntryKept, GameKept};

/// The games among `games` that count: neither archived nor withdrawn, and not one of a player
/// among `entries` who has withdrawn, since such a game counts for nothing on both sides: a player
/// who left partway met some of the others and not the rest.
#[must_use]
pub fn counting_games<'a>(entries: &[EntryKept], games: &'a [GameKept]) -> Vec<&'a GameKept> {
    let withdrawn: Vec<&str> = entries
        .iter()
        .filter(|entry| entry.withdrawn)
        .map(|entry| entry.id.as_str())
        .collect();
    games
        .iter()
        .filter(|game| {
            !game.archived
                && !game.withdrawn
                && !withdrawn.contains(&game.winner.as_str())
                && !withdrawn.contains(&game.loser.as_str())
        })
        .collect()
}

/// The points of a score as it was typed: the digits it begins with.
///
/// # Errors
///
/// A score that does not begin with its points.
pub fn points_of(typed: &str) -> Result<i64, Failure> {
    let points = Score::kept(typed, false)
        .map_err(|failure| failure.code().as_str())?
        .points();
    Ok(i64::try_from(points)?)
}

/// The margin by which `id` won `game`, or lost it as a negative.
///
/// # Errors
///
/// A score that does not begin with its points.
pub fn margin_of(game: &GameKept, id: &str) -> Result<i64, Failure> {
    let margin = points_of(&game.winner_score)? - points_of(&game.loser_score)?;
    Ok(if game.winner == id { margin } else { -margin })
}
