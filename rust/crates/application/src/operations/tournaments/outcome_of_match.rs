//! How a match between two players stands. Said apart from the page of a test, which asks it, so
//! that the teams' standings, which hold as that page does that two players meet in one match,
//! can ask it too, and the two cannot come to decide a match differently.

/// A game as a match is decided by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameOfMatch<'a> {
    /// Who won it, as the competition's games name them.
    pub winner: &'a str,
    /// Whether nobody won it.
    pub drawn: bool,
}

/// How a match between two players stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutcomeOfMatch<'a> {
    /// Whether it is over: one player beyond the other's reach, or every game played.
    pub decided: bool,
    /// Who won it where decided, and nothing where undecided or level.
    pub winner: Option<&'a str>,
}

/// How the match of the best of `best_of` that `played` are the games of stands between the
/// players `one` and `other`. It is decided once one of them is beyond the other's reach or every
/// game of it has been played, as the competition decides it before it refuses another game of
/// it, and it is won by whoever has won more of it. A drawn game is played but won by neither, so
/// a decided match can be level, and is shared.
#[must_use]
pub fn outcome_of_match<'a>(
    played: &[GameOfMatch<'_>],
    one: &'a str,
    other: &'a str,
    best_of: u32,
) -> OutcomeOfMatch<'a> {
    let won = |player: &str| {
        played
            .iter()
            .filter(|game| !game.drawn && game.winner == player)
            .count()
    };
    let (one_won, other_won) = (won(one), won(other));
    // More games kept than the match is the best of leaves none to play, as none left does.
    let left = (best_of as usize).saturating_sub(played.len());
    let decided = left == 0 || one_won.abs_diff(other_won) > left;
    let winner = match one_won.cmp(&other_won) {
        _ if !decided => None,
        std::cmp::Ordering::Greater => Some(one),
        std::cmp::Ordering::Less => Some(other),
        std::cmp::Ordering::Equal => None,
    };
    OutcomeOfMatch { decided, winner }
}
