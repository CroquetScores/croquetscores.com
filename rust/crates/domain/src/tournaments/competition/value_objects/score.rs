//! A player's score in a game, as the scorer wrote it down: its number of points, which is
//! the digits it begins with, and whatever follows them, as "26tp". What follows means
//! nothing to the site but is the scorer's, so it is kept, and the score is written exactly
//! as it was typed. Where what follows is one of the website's marks and nothing else, the
//! score is marked as the winner's, as "6w", which is how a game won on equal points says
//! who won it.

use std::fmt;

use crate::text::trim;
use crate::text::unicode::case::lowercase;
use crate::tournaments::value_objects::website::{Site, Website};
use crate::validation::{Code, ValidationError};

/// Every rule a score can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreCode {
    /// It does not begin with points a number can hold exactly.
    NoPoints,
}

impl Code for ScoreCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NoPoints => "Score.NoPoints",
        }
    }
}

// What follows a score's number to say its player won, on each site: each sport writes its
// own.
fn marks(site: Site) -> &'static [&'static str] {
    match site {
        Site::CroquetScores => &["w", "won", "winner"],
        Site::GateballScores => &["w", "won", "winner", "cb", "so"],
    }
}

// The most points a number can hold exactly: beyond that two different scores could read as
// the same, or as infinity, so it is no more points than no digits.
const MOST_POINTS: u128 = 9_007_199_254_740_991;

// The points a score begins with, and what follows them: the digits it begins with, which
// are the ASCII digits and no others, and whatever follows.
fn points_of(written: &str) -> Result<(u64, &str), ValidationError<ScoreCode>> {
    let ends = written
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(written.len());
    let (digits, rest) = written.split_at(ends);
    let points = digits
        .parse::<u128>()
        .ok()
        .filter(|points| *points <= MOST_POINTS)
        .ok_or_else(|| ValidationError::of(ScoreCode::NoPoints))?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "at most 2^53 less one, so it fits"
    )]
    Ok((points as u64, rest))
}

/// A player's score in a game, as the scorer wrote it down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    points: u64,
    written: String,
    marked: bool,
}

impl Score {
    /// The score `typed` says, read with `website`'s marks, without the whitespace at
    /// either end.
    ///
    /// # Errors
    ///
    /// `Score.NoPoints` where it does not begin with a digit.
    pub fn read(typed: &str, website: Website) -> Result<Self, ValidationError<ScoreCode>> {
        let written = trim(typed);
        let (points, rest) = points_of(written)?;
        let ending = lowercase(trim(rest));
        Ok(Self {
            points,
            written: written.to_owned(),
            marked: marks(website.site()).contains(&ending.as_str()),
        })
    }

    /// The score as a game kept it: written as it was typed, and whether it was marked when
    /// it was, which the website decided then.
    ///
    /// # Errors
    ///
    /// `Score.NoPoints` where it does not begin with a digit.
    pub fn kept(written: &str, marked: bool) -> Result<Self, ValidationError<ScoreCode>> {
        let (points, _) = points_of(written)?;
        Ok(Self {
            points,
            written: written.to_owned(),
            marked,
        })
    }

    /// Its points.
    #[must_use]
    pub fn points(&self) -> u64 {
        self.points
    }

    /// Whether it is marked as the winner's.
    #[must_use]
    pub fn marked(&self) -> bool {
        self.marked
    }

    /// Whether it has more points than `other`.
    #[must_use]
    pub fn is_more_than(&self, other: &Self) -> bool {
        self.points > other.points
    }
}

impl fmt::Display for Score {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.written)
    }
}
