//! The games of a competition as an app is told of them, worked out of what the read model keeps
//! of them (`competition_games`): who won and lost each, as the tournament knows them, and whether
//! it counts for nothing. Worked out when they are asked for and not kept, since whether a game
//! counts turns on players who can withdraw after it. A knockout's rounds and a test's matches,
//! which the TypeScript site works out besides, come with the operation that tells an app of them.

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use croquetscores_domain::read_only_date::ReadOnlyDate;

use super::competition_games::{GameKept, GamesKept};
use crate::failure::Failure;

/// Whoever a game names, as the tournament knows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhoPlayed {
    /// What the tournament keeps them by, which never changes.
    pub player_id: String,
    /// Their name.
    pub name: String,
}

/// One side of a game: the player, and their score as it was typed, such as "26tp".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideOfGameToTell {
    /// What the tournament keeps them by.
    pub player_id: String,
    /// Their name.
    pub name: String,
    /// Their score, as it was typed.
    pub score: String,
}

/// One game of a competition, as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameToTell {
    /// Its id, as it is written.
    pub id: String,
    /// Where the game was drawn, which of the two is called the winner is only the order they
    /// were typed.
    pub winner: SideOfGameToTell,
    /// The other of the two.
    pub loser: SideOfGameToTell,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing.
    pub withdrawn: bool,
    /// When it was last changed.
    pub changed_at: ReadOnlyDate,
}

/// The games in use of a competition of the kind `kind`, in the order they are kept, each told
/// with its players as `who` says them, by the id the games name them by.
///
/// # Errors
///
/// A game names a player `who` lacks. A gap is never told as if it were a player: it means the
/// read models are not whole, as when they have not been made again after a migration.
pub fn games_to_tell<S: BuildHasher>(
    kind: &str,
    kept: &GamesKept,
    who: &HashMap<String, WhoPlayed, S>,
) -> Result<Vec<GameToTell>, Failure> {
    let who_is = |id: &str| -> Result<&WhoPlayed, Failure> {
        who.get(id).ok_or_else(|| {
            format!("A game of the competition names a player it lacks: {id}").into()
        })
    };
    let withdrawn_players: HashSet<&str> = kept
        .entries
        .iter()
        .filter(|entry| entry.withdrawn)
        .map(|entry| entry.id.as_str())
        .collect();
    // What counts for nothing is still told, and told as withdrawn: a game withdrawn itself, and
    // in a block or a Swiss a withdrawn player's. In a knockout each decided a match that stands.
    let counts_for_nothing = |game: &GameKept| {
        (kind == "block" || kind == "swiss")
            && (game.withdrawn
                || withdrawn_players.contains(game.winner.as_str())
                || withdrawn_players.contains(game.loser.as_str()))
    };
    let side = |id: &str, score: &str| -> Result<SideOfGameToTell, Failure> {
        let who = who_is(id)?;
        Ok(SideOfGameToTell {
            player_id: who.player_id.clone(),
            name: who.name.clone(),
            score: score.to_owned(),
        })
    };
    kept.games
        .iter()
        .filter(|game| !game.archived)
        .map(|game| {
            Ok(GameToTell {
                id: game.id.clone(),
                winner: side(&game.winner, &game.winner_score)?,
                loser: side(&game.loser, &game.loser_score)?,
                drawn: game.drawn,
                withdrawn: counts_for_nothing(game),
                changed_at: game.changed_at,
            })
        })
        .collect()
}
