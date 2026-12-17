//! What a player brings into a competition from play it did not score: the matches, games
//! and hoops won and lost, and the net SF% of an Advantage competition. Each count is
//! optional, and one left out is kept as nothing rather than as 0, so that whoever changes it
//! later sees it as it was left.

use crate::validation::{
    Broken, Code, Field, FieldRule, ValidationError, Validator, is_safe_integer,
};

/// The seven counts, in the order they are asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CarryForwardCount {
    /// The match wins.
    MatchWins,
    /// The match losses.
    MatchLosses,
    /// The game wins.
    GameWins,
    /// The game losses.
    GameLosses,
    /// The hoops for.
    HoopsFor,
    /// The hoops against.
    HoopsAgainst,
    /// The net SF%: the percentage points made less those made against, which an Advantage
    /// competition totals in place of hoops.
    NetSf,
}

impl CarryForwardCount {
    /// Every count, in the order they are asked.
    pub const ALL: [Self; 7] = [
        CarryForwardCount::MatchWins,
        CarryForwardCount::MatchLosses,
        CarryForwardCount::GameWins,
        CarryForwardCount::GameLosses,
        CarryForwardCount::HoopsFor,
        CarryForwardCount::HoopsAgainst,
        CarryForwardCount::NetSf,
    ];
}

impl Field for CarryForwardCount {
    fn name(self) -> &'static str {
        match self {
            Self::MatchWins => "matchWins",
            Self::MatchLosses => "matchLosses",
            Self::GameWins => "gameWins",
            Self::GameLosses => "gameLosses",
            Self::HoopsFor => "hoopsFor",
            Self::HoopsAgainst => "hoopsAgainst",
            Self::NetSf => "netSf",
        }
    }
}

/// Every rule a carry forward can break. Each count has codes of its own, so that a form
/// can say the refusal beside the count it is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryForwardCode {
    /// Match wins is not a whole number held exactly.
    MatchWinsNotWhole,
    /// Match wins is below 0.
    MatchWinsBelowZero,
    /// Match losses is not a whole number held exactly.
    MatchLossesNotWhole,
    /// Match losses is below 0.
    MatchLossesBelowZero,
    /// Game wins is not a whole number held exactly.
    GameWinsNotWhole,
    /// Game wins is below 0.
    GameWinsBelowZero,
    /// Game losses is not a whole number held exactly.
    GameLossesNotWhole,
    /// Game losses is below 0.
    GameLossesBelowZero,
    /// Hoops for is not a whole number held exactly.
    HoopsForNotWhole,
    /// Hoops for is below 0.
    HoopsForBelowZero,
    /// Hoops against is not a whole number held exactly.
    HoopsAgainstNotWhole,
    /// Hoops against is below 0.
    HoopsAgainstBelowZero,
    /// Net SF% is not a whole number held exactly. It has no rule against being below 0, since
    /// more points can be made against a player than they made.
    NetSfNotWhole,
}

impl Code for CarryForwardCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::MatchWinsNotWhole => "CarryForward.MatchWinsNotWhole",
            Self::MatchWinsBelowZero => "CarryForward.MatchWinsBelowZero",
            Self::MatchLossesNotWhole => "CarryForward.MatchLossesNotWhole",
            Self::MatchLossesBelowZero => "CarryForward.MatchLossesBelowZero",
            Self::GameWinsNotWhole => "CarryForward.GameWinsNotWhole",
            Self::GameWinsBelowZero => "CarryForward.GameWinsBelowZero",
            Self::GameLossesNotWhole => "CarryForward.GameLossesNotWhole",
            Self::GameLossesBelowZero => "CarryForward.GameLossesBelowZero",
            Self::HoopsForNotWhole => "CarryForward.HoopsForNotWhole",
            Self::HoopsForBelowZero => "CarryForward.HoopsForBelowZero",
            Self::HoopsAgainstNotWhole => "CarryForward.HoopsAgainstNotWhole",
            Self::HoopsAgainstBelowZero => "CarryForward.HoopsAgainstBelowZero",
            Self::NetSfNotWhole => "CarryForward.NetSfNotWhole",
        }
    }
}

/// Each count, as it is given, before anything is asked of it: nothing where nothing is
/// carried forward.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CarryForwardCounts {
    /// The match wins, or nothing where nothing is carried forward.
    pub match_wins: Option<f64>,
    /// The match losses, or nothing where nothing is carried forward.
    pub match_losses: Option<f64>,
    /// The game wins, or nothing where nothing is carried forward.
    pub game_wins: Option<f64>,
    /// The game losses, or nothing where nothing is carried forward.
    pub game_losses: Option<f64>,
    /// The hoops for, or nothing where nothing is carried forward.
    pub hoops_for: Option<f64>,
    /// The hoops against, or nothing where nothing is carried forward.
    pub hoops_against: Option<f64>,
    /// The net SF%, or nothing where nothing is carried forward.
    pub net_sf: Option<f64>,
}

impl CarryForwardCounts {
    fn of(&self, count: CarryForwardCount) -> Option<f64> {
        match count {
            CarryForwardCount::MatchWins => self.match_wins,
            CarryForwardCount::MatchLosses => self.match_losses,
            CarryForwardCount::GameWins => self.game_wins,
            CarryForwardCount::GameLosses => self.game_losses,
            CarryForwardCount::HoopsFor => self.hoops_for,
            CarryForwardCount::HoopsAgainst => self.hoops_against,
            CarryForwardCount::NetSf => self.net_sf,
        }
    }
}

type CountRule = FieldRule<CarryForwardCounts, CarryForwardCount, CarryForwardCode>;

// A rule about one count, which a count left out breaks neither of: it is nothing carried
// forward rather than a number.
macro_rules! rule {
    ($count:ident, $field:ident, $code:ident, $broken:expr) => {
        CountRule {
            field: CarryForwardCount::$count,
            code: CarryForwardCode::$code,
            is_broken_by: |given| given.$field.is_some_and($broken),
        }
    };
}

// A whole number the platform holds exactly, as an order is, and from 0 up but for net SF%.
// Asked a count at a time, in the order the counts are named, so the first count broken is the
// one refused.
static COUNTS: Validator<CarryForwardCounts, CarryForwardCount, CarryForwardCode> = Validator::new(
    &[
        rule!(MatchWins, match_wins, MatchWinsNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(MatchWins, match_wins, MatchWinsBelowZero, |value| value
            < 0.0),
        rule!(MatchLosses, match_losses, MatchLossesNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(
            MatchLosses,
            match_losses,
            MatchLossesBelowZero,
            |value| value < 0.0
        ),
        rule!(GameWins, game_wins, GameWinsNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(GameWins, game_wins, GameWinsBelowZero, |value| value < 0.0),
        rule!(GameLosses, game_losses, GameLossesNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(GameLosses, game_losses, GameLossesBelowZero, |value| value
            < 0.0),
        rule!(HoopsFor, hoops_for, HoopsForNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(HoopsFor, hoops_for, HoopsForBelowZero, |value| value < 0.0),
        rule!(HoopsAgainst, hoops_against, HoopsAgainstNotWhole, |value| {
            !is_safe_integer(value)
        }),
        rule!(
            HoopsAgainst,
            hoops_against,
            HoopsAgainstBelowZero,
            |value| value < 0.0
        ),
        rule!(NetSf, net_sf, NetSfNotWhole, |value| {
            !is_safe_integer(value)
        }),
    ],
    &[],
);

/// What a player brings into a competition from play it did not score.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CarryForward {
    match_wins: Option<i64>,
    match_losses: Option<i64>,
    game_wins: Option<i64>,
    game_losses: Option<i64>,
    hoops_for: Option<i64>,
    hoops_against: Option<i64>,
    net_sf: Option<i64>,
}

impl CarryForward {
    /// The carry forward of `given`.
    ///
    /// # Errors
    ///
    /// The first count broken, in the order the counts are named.
    pub fn new(given: CarryForwardCounts) -> Result<Self, ValidationError<CarryForwardCode>> {
        COUNTS.ensure_valid(&given)?;
        // Signed, every count alike, since net SF% can be below 0 and one type for all seven
        // keeps `of` one answer; the rules above keep the rest from 0 up.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "whole numbers that are exactly held, or nothing, so they fit"
        )]
        let kept = |count: CarryForwardCount| given.of(count).map(|value| value as i64);
        Ok(Self {
            match_wins: kept(CarryForwardCount::MatchWins),
            match_losses: kept(CarryForwardCount::MatchLosses),
            game_wins: kept(CarryForwardCount::GameWins),
            game_losses: kept(CarryForwardCount::GameLosses),
            hoops_for: kept(CarryForwardCount::HoopsFor),
            hoops_against: kept(CarryForwardCount::HoopsAgainst),
            net_sf: kept(CarryForwardCount::NetSf),
        })
    }

    /// Every rule `given` breaks, in the order the counts are named, each with the count it
    /// is about, for whatever asks before making one.
    #[must_use]
    pub fn check(given: &CarryForwardCounts) -> Vec<Broken<CarryForwardCount, CarryForwardCode>> {
        COUNTS.check(given)
    }

    /// Nothing carried forward in any count.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The count `count`, or nothing where nothing is carried forward in it.
    #[must_use]
    pub fn of(&self, count: CarryForwardCount) -> Option<i64> {
        match count {
            CarryForwardCount::MatchWins => self.match_wins,
            CarryForwardCount::MatchLosses => self.match_losses,
            CarryForwardCount::GameWins => self.game_wins,
            CarryForwardCount::GameLosses => self.game_losses,
            CarryForwardCount::HoopsFor => self.hoops_for,
            CarryForwardCount::HoopsAgainst => self.hoops_against,
            CarryForwardCount::NetSf => self.net_sf,
        }
    }

    /// Whether any count is carried forward, a count of 0 among them.
    #[must_use]
    pub fn carries_anything(&self) -> bool {
        CarryForwardCount::ALL
            .into_iter()
            .any(|count| self.of(count).is_some())
    }
}
