//! Where the players of a block are placed: what every page that puts a block's players in order
//! shares, so that it is worked out once.

use std::collections::HashMap;

use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;

/// What placing a player of a block asks of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerToPlace {
    /// What the block's games name them by.
    pub id: String,
    /// Whether they have withdrawn, so that their games count for nothing.
    pub withdrawn: bool,
    /// The matches they have won, with what they carry forward.
    pub matches_won: i64,
    /// The matches they have lost, the same way.
    pub matches_lost: i64,
    /// The games they have won less those they have lost.
    pub net_games: i64,
    /// The hoops they have scored less those scored against them.
    pub net_hoops: i64,
}

/// A match somebody won, by the two players' ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecidedMatch {
    /// Who won it.
    pub winner: String,
    /// Who lost it.
    pub loser: String,
}

/// The place a player is given, and whether others have it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placing {
    /// Their place, the first being 1.
    pub place: usize,
    /// Whether another player has the same place.
    pub shared: bool,
}

/// What a tie break can tell players level on the share apart by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TellsApartBy {
    /// The games each has won less those they have lost.
    NetGames,
    /// The hoops each has scored less those scored against them.
    NetHoops,
    /// The matches each has won against the others less those they lost to them.
    WhoBeatWho,
}

/// The players of a block placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedPlayers {
    /// The ids of the players in order, best first: those who cannot be told apart in the block's
    /// order, and those who have withdrawn last.
    pub ranked: Vec<String>,
    /// The place of each player who has one: not a player who has withdrawn.
    pub placings: HashMap<String, Placing>,
    /// Whether any two players who have not withdrawn are level on the share of their decided
    /// matches they have won, which is what a tie break is for.
    pub level_on_matches_won: bool,
    /// What told apart players level on the share, in the order it was looked at, so that a page
    /// can say so without knowing the rules for itself: nothing where the tie break tells nobody
    /// apart.
    pub tells_apart_by: Vec<TellsApartBy>,
}

// The share of the matches a player has decided that they have won, and nothing where they have
// decided none. Equal shares are equal however they were made, since a division is rounded the same
// way whatever the numbers it divides.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of matches is far below where an `f64` stops counting exactly"
)]
fn share_of(player: &PlayerToPlace) -> f64 {
    let decided = player.matches_won + player.matches_lost;
    if decided == 0 {
        0.0
    } else {
        player.matches_won as f64 / decided as f64
    }
}

// `players` in runs of those with the same `key`, the greatest first. Each run keeps the order its
// players came in, since a sort that keeps the order of equals leaves them in the block's.
#[expect(
    clippy::float_cmp,
    reason = "the keys were sorted by `total_cmp`, and a run is of keys that are exactly the same"
)]
fn runs_by_most<'a>(
    players: &[&'a PlayerToPlace],
    key: impl Fn(&PlayerToPlace) -> f64,
) -> Vec<Vec<&'a PlayerToPlace>> {
    let mut sorted = players.to_vec();
    sorted.sort_by(|one, other| key(other).total_cmp(&key(one)));
    let mut runs: Vec<Vec<&PlayerToPlace>> = Vec::new();
    for player in sorted {
        match runs.last_mut() {
            Some(run) if run.first().is_some_and(|first| key(first) == key(player)) => {
                run.push(player);
            }
            _ => runs.push(vec![player]),
        }
    }
    runs
}

// `players`, all level, told apart by who beat who among them and nobody else: each is given the
// matches they won against the others less the matches they lost to them. Those still level are
// told apart again among themselves, since a player's result against someone already placed above
// or below them says nothing of those who are not, and what cannot be told apart by it stays
// together: players who beat one another in a ring, who never met, or whose matches were shared.
// Only the games played in the block can say who beat whom, so what a player carries forward from
// play elsewhere says nothing here though it counts towards the matches they have won.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of matches is far below where an `f64` stops counting exactly"
)]
fn by_who_beat_who<'a>(
    players: &[&'a PlayerToPlace],
    matches: &[DecidedMatch],
) -> Vec<Vec<&'a PlayerToPlace>> {
    let mut net: HashMap<&str, i64> = players
        .iter()
        .map(|player| (player.id.as_str(), 0))
        .collect();
    // Both read before either is written, as the TypeScript does, so that a match somebody is
    // said to have won against themselves counts against them as it does there.
    for decided in matches {
        let (Some(&won), Some(&lost)) = (
            net.get(decided.winner.as_str()),
            net.get(decided.loser.as_str()),
        ) else {
            continue;
        };
        net.insert(decided.winner.as_str(), won + 1);
        net.insert(decided.loser.as_str(), lost - 1);
    }
    let runs = runs_by_most(players, |player| {
        net.get(player.id.as_str()).copied().unwrap_or_default() as f64
    });
    if runs.len() == 1 {
        runs
    } else {
        runs.iter()
            .flat_map(|run| by_who_beat_who(run, matches))
            .collect()
    }
}

// What tells apart players level on the share, one step after another, each working on those the
// one before left level.
fn steps_for(tie_break: TieBreak, best_of: u32) -> Vec<TellsApartBy> {
    if tie_break == TieBreak::WHO_BEAT_WHO {
        vec![TellsApartBy::WhoBeatWho]
    } else if tie_break == TieBreak::NET_GAMES_NET_HOOPS_WHO_BEAT_WHO {
        // Where each match is a single game a game won is a match won, so net games would only
        // say again what the share has.
        if best_of == 1 {
            vec![TellsApartBy::NetHoops, TellsApartBy::WhoBeatWho]
        } else {
            vec![
                TellsApartBy::NetGames,
                TellsApartBy::NetHoops,
                TellsApartBy::WhoBeatWho,
            ]
        }
    } else {
        Vec::new()
    }
}

// `level` told apart by `step`, in runs as `runs_by_most` makes them.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of games or hoops is far below where an `f64` stops counting exactly"
)]
fn told_apart<'a>(
    step: TellsApartBy,
    level: &[&'a PlayerToPlace],
    matches: &[DecidedMatch],
) -> Vec<Vec<&'a PlayerToPlace>> {
    match step {
        TellsApartBy::NetGames => runs_by_most(level, |player| player.net_games as f64),
        TellsApartBy::NetHoops => runs_by_most(level, |player| player.net_hoops as f64),
        TellsApartBy::WhoBeatWho => by_who_beat_who(level, matches),
    }
}

// Whether any play has been counted among the players who have not withdrawn: a match decided, or
// games and hoops, which carrying forward counts as well. Until then every player is level at
// nothing, and placing them all first would say a tie where there has been no play to tie.
fn any_play(players: &[PlayerToPlace], matches: &[DecidedMatch]) -> bool {
    !matches.is_empty()
        || players.iter().any(|player| {
            !player.withdrawn
                && (player.matches_won + player.matches_lost > 0
                    || player.net_games != 0
                    || player.net_hoops != 0)
        })
}

/// What a block's tie break tells players level on the share apart by, in the order it looks,
/// where each match is the best of `best_of`.
#[must_use]
pub fn tells_apart_by_of(tie_break: TieBreak, best_of: u32) -> Vec<TellsApartBy> {
    steps_for(tie_break, best_of)
}

/// `players`, in the block's order, placed. They are first placed by the share of their decided
/// matches that they have won, and those level on that are told apart by `tie_break`; those who
/// cannot be told apart share a place, which is the place of the first of them, and the player
/// after them is placed after the places they cover. A player who has withdrawn is placed after
/// everybody and has no place, since their games count for nothing. Where nothing has been played
/// yet nobody has a place, and nobody is level.
///
/// `matches` are the matches somebody won, among `players`, and `best_of` is what each match is
/// the best of.
#[must_use]
pub fn place_players(
    players: &[PlayerToPlace],
    matches: &[DecidedMatch],
    tie_break: TieBreak,
    best_of: u32,
) -> PlacedPlayers {
    let steps = steps_for(tie_break, best_of);
    if !any_play(players, matches) {
        return PlacedPlayers {
            ranked: players.iter().map(|player| player.id.clone()).collect(),
            placings: HashMap::new(),
            level_on_matches_won: false,
            tells_apart_by: steps,
        };
    }
    let playing: Vec<&PlayerToPlace> = players.iter().filter(|player| !player.withdrawn).collect();
    let share_runs = runs_by_most(&playing, share_of);
    let runs: Vec<Vec<&PlayerToPlace>> = share_runs
        .iter()
        .flat_map(|run| {
            steps.iter().fold(vec![run.clone()], |told, step| {
                told.iter()
                    .flat_map(|level| told_apart(*step, level, matches))
                    .collect()
            })
        })
        .collect();
    let mut placings = HashMap::new();
    let mut before = 0;
    for run in &runs {
        for player in run {
            placings.insert(
                player.id.clone(),
                Placing {
                    place: before + 1,
                    shared: run.len() > 1,
                },
            );
        }
        before += run.len();
    }
    PlacedPlayers {
        ranked: runs
            .iter()
            .flatten()
            .map(|player| player.id.clone())
            .chain(
                players
                    .iter()
                    .filter(|player| player.withdrawn)
                    .map(|player| player.id.clone()),
            )
            .collect(),
        placings,
        level_on_matches_won: share_runs.iter().any(|run| run.len() > 1),
        tells_apart_by: steps,
    }
}
