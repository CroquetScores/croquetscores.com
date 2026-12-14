//! How a knockout has been played so far, worked out afresh from its draw, its players in the
//! competition's order, the order they withdrew in and the games that count, rather than kept, so
//! that archiving or restoring a game is only ever that game changing.

use super::CompetitionPlayer;
use super::CompetitionPlayerId;
use super::Game;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;

/// The order of the place `place` of a losers knockout, the first place being 0. Orders start
/// above nought, so the places are given the steps players are usually given.
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a place is one of a draw's, and a draw has far fewer than i64::MAX places"
)]
pub fn order_of_place(place: u64) -> i64 {
    (place as i64 + 1) * crate::tournaments::orders::ORDER_STEP
}

/// One side of a match.
#[derive(Debug, Clone, PartialEq)]
pub enum Side {
    /// A player.
    Player(CompetitionPlayer),
    /// Nobody: a place with nobody in it, a bye, or nobody coming through to it.
    Nobody,
    /// Somebody not yet known, where the match before it is not yet decided.
    NotYetKnown,
}

impl Side {
    fn is_player(&self, id: &CompetitionPlayerId) -> bool {
        matches!(self, Self::Player(player) if player.id() == id)
    }

    fn player_id(&self) -> Option<&CompetitionPlayerId> {
        match self {
            Self::Player(player) => Some(player.id()),
            Self::Nobody | Self::NotYetKnown => None,
        }
    }
}

/// A match in one round of a knockout.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    /// The round it is in, the first being 0.
    pub round: usize,
    /// Its two sides.
    pub sides: [Side; 2],
    /// The games that count between its two players, in the order they were added.
    pub games: Vec<Game>,
    /// Whoever goes through.
    pub winner: Side,
    /// Whether a player won it by playing, rather than by a bye or a walkover.
    pub won_by_playing: bool,
}

fn between(game: &Game, one: &CompetitionPlayerId, other: &CompetitionPlayerId) -> bool {
    (game.winner() == one && game.loser() == other)
        || (game.winner() == other && game.loser() == one)
}

// The match of a round with the sides `sides`, given the games that count, the best-of of the round,
// whether each player has played on past a match, and when each withdrew.
fn decided(
    round: usize,
    sides: &[Side; 2],
    games: &[Game],
    best_of: u64,
    played_on: &dyn Fn(&CompetitionPlayerId) -> bool,
    withdrew_at: &dyn Fn(&CompetitionPlayerId) -> Option<usize>,
) -> Match {
    let [one, other] = sides;
    let finish = |winner: Side, won_by_playing: bool, played: Vec<Game>| Match {
        round,
        sides: sides.clone(),
        games: played,
        winner,
        won_by_playing,
    };
    if matches!(one, Side::NotYetKnown) || matches!(other, Side::NotYetKnown) {
        return finish(Side::NotYetKnown, false, Vec::new());
    }
    // A withdrawn player loses a bye they had not used when they withdrew, and goes through one they
    // had, so that the games they played after it count.
    let bye_to = |side: &Side| -> Side {
        match side {
            Side::Player(player) if player.withdrawn() && !played_on(player.id()) => Side::Nobody,
            other => other.clone(),
        }
    };
    if matches!(one, Side::Nobody) {
        return finish(bye_to(other), false, Vec::new());
    }
    if matches!(other, Side::Nobody) {
        return finish(bye_to(one), false, Vec::new());
    }
    let (Some(one_id), Some(other_id)) = (one.player_id(), other.player_id()) else {
        unreachable!("both sides are players here");
    };
    let played: Vec<Game> = games
        .iter()
        .filter(|game| between(game, one_id, other_id))
        .cloned()
        .collect();
    // More than half of the round's best-of wins the match.
    let needed = best_of / 2 + 1;
    for side in [one, other] {
        let id = side.player_id().expect("a player");
        let won = played.iter().filter(|game| game.winner() == id).count() as u64;
        if won >= needed {
            return finish(side.clone(), true, played);
        }
    }
    let one_withdrawn = matches!(one, Side::Player(entrant) if entrant.withdrawn());
    let other_withdrawn = matches!(other, Side::Player(entrant) if entrant.withdrawn());
    // A withdrawn player loses every match of theirs not already decided. Of two, the one who
    // withdrew first lost it then, so the other had won it by the time they withdrew.
    if one_withdrawn && other_withdrawn {
        let later = if withdrew_at(one_id) > withdrew_at(other_id) {
            one
        } else {
            other
        };
        return finish(later.clone(), false, played);
    }
    if one_withdrawn {
        return finish(other.clone(), false, played);
    }
    if other_withdrawn {
        return finish(one.clone(), false, played);
    }
    finish(Side::NotYetKnown, false, played)
}

/// Every match of a knockout with `draw`, round by round, given its `players` in the competition's
/// order (byes among them), those withdrawn in the order they withdrew, and the `games` that count.
/// The players fill the draw's places in order, the first meeting the second, and the winners of
/// two matches drawn next to each other meet in the next round. Where `placed_by_order` is set, as
/// in a losers knockout, each place is filled by the player who has its order, and one still empty
/// is somebody not yet known.
///
/// # Panics
///
/// Never in practice: the bye's id is written as an id, and a match is decided by its games only
/// once both its sides are players.
#[must_use]
pub fn knockout_play(
    draw: &KnockoutDraw,
    players: &[CompetitionPlayer],
    withdrawals: &[CompetitionPlayerId],
    games: &[Game],
    placed_by_order: bool,
) -> Vec<Match> {
    let places = draw.places();
    let mut entrants: Vec<Side> = (0..places)
        .map(|place| {
            let player = if placed_by_order {
                match players
                    .iter()
                    .find(|each| each.order() == order_of_place(place))
                {
                    Some(player) => Some(player),
                    None => return Side::NotYetKnown,
                }
            } else {
                usize::try_from(place)
                    .ok()
                    .and_then(|place| players.get(place))
            };
            match player {
                // A bye fills a place, but is nobody.
                Some(player) if !player.is_bye() => Side::Player(player.clone()),
                _ => Side::Nobody,
            }
        })
        .collect();
    let mut matches: Vec<Match> = Vec::new();
    for (round, best_of) in draw.rounds().iter().enumerate() {
        let mut next: Vec<Side> = Vec::new();
        let mut place = 0;
        while place < entrants.len() {
            let sides = [
                entrants.get(place).cloned().unwrap_or(Side::Nobody),
                entrants.get(place + 1).cloned().unwrap_or(Side::Nobody),
            ];
            // A game of a player not counted in a match so far is of a later round, since each player
            // is in one match of each round.
            let counted: Vec<&Game> = matches.iter().flat_map(|done| done.games.iter()).collect();
            let played_on = |id: &CompetitionPlayerId| {
                games.iter().any(|game| {
                    (game.winner() == id || game.loser() == id)
                        && !counted.iter().any(|done| done.id() == game.id())
                })
            };
            let withdrew_at =
                |id: &CompetitionPlayerId| withdrawals.iter().position(|each| each == id);
            let found = decided(
                round,
                &sides,
                games,
                best_of.count(),
                &played_on,
                &withdrew_at,
            );
            next.push(found.winner.clone());
            matches.push(found);
            place += 2;
        }
        entrants = next;
    }
    matches
}

/// Who lost each match of `round` in `play`, the first being 0, in the order of the draw: the player
/// who did not go through; nobody where the match was a bye; or not yet known where it is not decided.
#[must_use]
pub fn losers_of_round(play: &[Match], round: usize) -> Vec<Side> {
    play.iter()
        .filter(|found| found.round == round)
        .map(|found| {
            if matches!(found.winner, Side::NotYetKnown) {
                return Side::NotYetKnown;
            }
            let winner = found.winner.player_id();
            found
                .sides
                .iter()
                .find(|side| matches!(side, Side::Player(_)) && side.player_id() != winner)
                .cloned()
                .unwrap_or(Side::Nobody)
        })
        .collect()
}

/// Whether `side` is the player `id`.
#[must_use]
pub fn is_player(side: &Side, id: &CompetitionPlayerId) -> bool {
    side.is_player(id)
}
