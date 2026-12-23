//! The standings of a Swiss, worked out of what the games read model keeps of it: each player's
//! entry and the games played.

use crate::mediator::failure::Failure;
use crate::operations::tournaments::its_competitions::competition_games::{
    Counted, EntryKept, GameKept,
};
use crate::operations::tournaments::its_competitions::games_that_count::{
    counting_games, margin_of,
};

/// One player's line of a Swiss's standings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingOfSwiss {
    /// The id the Swiss gives the player, which its games name them by.
    pub entry_id: String,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
    /// Games played, with the game wins and losses they carry forward.
    pub games_played: i64,
    /// Games won, with the game wins they carry forward.
    pub games_won: i64,
    /// Points scored less points scored against, with the hoops for and against they carry
    /// forward, or in a Swiss played as Advantage, the net SF% they carry forward.
    pub net_hoops: i64,
}

/// The standings of a Swiss whose `entries`, in its order, played `games`: the greater share of
/// the games each has won first, then the more net hoops, and otherwise as they were. A player who
/// has played no game has no share, and comes after every player who has, since nothing yet says
/// where they stand; a player who has withdrawn comes after everybody who has not. Nobody shares a
/// place in a Swiss: the order is the places. A Swiss played as Advantage, as `advantage` says,
/// counts the net SF% carried forward and no hoops, and any other Swiss the hoops and no net SF%
/// (`Carried::counted`).
///
/// # Errors
///
/// A score kept that does not begin with its points.
#[expect(
    clippy::cast_possible_wrap,
    reason = "a count of a Swiss's games is far below where an `i64` wraps"
)]
pub fn stand_swiss(
    entries: &[EntryKept],
    games: &[GameKept],
    advantage: bool,
) -> Result<Vec<StandingOfSwiss>, Failure> {
    let counting = counting_games(entries, games);
    let mut totals = Vec::with_capacity(entries.len());
    for entry in entries {
        let carried = if entry.withdrawn {
            Counted::default()
        } else {
            entry.carried.counted(advantage)
        };
        let theirs: Vec<&&GameKept> = counting
            .iter()
            .filter(|game| game.winner == entry.id || game.loser == entry.id)
            .collect();
        let mut margins = 0;
        for game in &theirs {
            margins += margin_of(game, &entry.id)?;
        }
        totals.push(StandingOfSwiss {
            entry_id: entry.id.clone(),
            withdrawn: entry.withdrawn,
            games_played: theirs.len() as i64 + carried.game_wins + carried.game_losses,
            games_won: theirs
                .iter()
                .filter(|game| !game.drawn && game.winner == entry.id)
                .count() as i64
                + carried.game_wins,
            net_hoops: margins + carried.hoops_for - carried.hoops_against + carried.net_sf,
        });
    }
    // Compared as fractions, by multiplying across, so that two equal shares are equal however
    // they were made.
    let mut played: Vec<StandingOfSwiss> = totals
        .iter()
        .filter(|total| !total.withdrawn && total.games_played > 0)
        .cloned()
        .collect();
    played.sort_by(|one, other| {
        (other.games_won * one.games_played)
            .cmp(&(one.games_won * other.games_played))
            .then(other.net_hoops.cmp(&one.net_hoops))
    });
    Ok(played
        .into_iter()
        .chain(
            totals
                .iter()
                .filter(|total| !total.withdrawn && total.games_played == 0)
                .cloned(),
        )
        .chain(totals.iter().filter(|total| total.withdrawn).cloned())
        .collect())
}
