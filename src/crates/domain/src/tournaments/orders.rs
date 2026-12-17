//! Putting things in order, and moving them.
//!
//! Whatever is listed by order is listed lowest first, with orders left far
//! apart when they are given so that one can later be put between two others, or
//! moved past one, by giving it one order and leaving every other as it is.
//! Every kind of thing listed this way keeps the same rules about the number and
//! does the same sum to find where something goes, so they are written here once.
//!
//! An order is a whole number that an `f64` holds exactly, so at most 2^53 - 1,
//! as orders have always been kept, and kept here as one once `check_order` has
//! said so. What `order_after` and `order_past` give is not checked: it is for
//! whoever keeps the order to check it, and a list that has reached the end of
//! the numbers gives one that is refused.

use std::fmt;
use std::str::FromStr;

/// How far apart things are put in a list ordered by number, so that one can
/// later be put between two others without either of them moving.
pub const ORDER_STEP: i64 = 10_000;

/// The most an `f64` holds exactly: 2^53 - 1. One beyond that is not reliably
/// the number it was given, so two orders could be told apart by nothing.
const MOST_HELD_EXACTLY: f64 = 9_007_199_254_740_991.0;

/// Why a number is not an order. Named for the rule: the owner puts its
/// own name before it, as in `Team.OrderNotWhole`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    /// It is not a whole number the platform holds exactly.
    NotWhole,
    /// It is less than 1.
    TooSmall,
}

impl OrderError {
    /// The code of the rule broken, without the name of whatever is listed.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::NotWhole => "OrderNotWhole",
            Self::TooSmall => "OrderTooSmall",
        }
    }
}

impl fmt::Display for OrderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for OrderError {}

/// The order `order` is, once it is known to be one.
///
/// Both rules are asked, in this order, and the first broken is the one named:
/// a number that is not whole is refused as that, whatever else is wrong with it.
///
/// # Errors
///
/// `OrderNotWhole` where it is not a whole number held exactly, and
/// `OrderTooSmall` where it is less than 1.
#[expect(
    clippy::cast_possible_truncation,
    reason = "it is whole and no more than 2^53 - 1"
)]
pub fn check_order(order: f64) -> Result<i64, OrderError> {
    if !order.is_finite() || order.fract() != 0.0 || order.abs() > MOST_HELD_EXACTLY {
        Err(OrderError::NotWhole)
    } else if order < 1.0 {
        Err(OrderError::TooSmall)
    } else {
        Ok(order as i64)
    }
}

/// `ORDER_STEP` more than the highest order among `ordered`, for something put
/// last: one added, or one archived. Every one counts, whether archived or not,
/// so that no order is ever given twice.
///
/// The orders are those that passed `check_order`. After the highest there is,
/// 2^53 - 1, this gives one that `check_order` refuses as not whole.
///
/// # Panics
///
/// Never in practice: the orders are those that passed `check_order`, at most
/// 2^53 - 1, far below where an `i64` ends. One within `ORDER_STEP` of
/// `i64::MAX` overflows the sum, which panics where overflow is checked, as it
/// is in the development and test builds, and wraps in the release build, where
/// it is not.
#[must_use]
pub fn order_after(ordered: impl IntoIterator<Item = i64>) -> i64 {
    ordered.into_iter().fold(0, i64::max) + ORDER_STEP
}

/// Which way something is moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Towards the front.
    Up,
    /// Towards the back.
    Down,
}

/// What a word that is not a way to move something is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotADirection;

impl fmt::Display for NotADirection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The word is not up or down.")
    }
}

impl std::error::Error for NotADirection {}

impl FromStr for Direction {
    type Err = NotADirection;

    /// The way `written` says: up or down, as written, and nothing else. Moving a team, a team's
    /// player, a tournament's player, a competition, a competition's player and a test's game read
    /// it the same.
    ///
    /// # Errors
    ///
    /// `NotADirection` where it is anything else, in another case included.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        match written {
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            _ => Err(NotADirection),
        }
    }
}

/// The order something moved past the one at `at` in `ordered`, lowest first, is
/// given: just before it when moving up, just after it when moving down, halfway
/// into the room between it and whatever lies next to it, archived or not. Put
/// first, half the order of the one it comes before; put last, `ORDER_STEP`
/// more than the highest. Nothing, where there is no whole number left in the
/// room.
///
/// `at` is a place in `ordered`, which is what whoever moves something always
/// has. A place that is not there is answered, and not refused: moving it up
/// past the end gives the order of something put last, which can be one
/// already given, and moving it down gives nothing.
///
/// # Panics
///
/// Never in practice: the orders are those that passed `check_order`, at most
/// 2^53 - 1, so the two either side add up to far below where an `i64` ends.
/// Where they add up to more than `i64::MAX`, or one put last is within
/// `ORDER_STEP` of it, the sum overflows, which panics where overflow is
/// checked, as it is in the development and test builds, and wraps in the
/// release build, where it is not.
#[must_use]
pub fn order_past(ordered: &[i64], at: usize, direction: Direction) -> Option<i64> {
    let order_at = |index: Option<usize>| index.and_then(|index| ordered.get(index)).copied();
    let (lower, upper) = match direction {
        Direction::Up => (order_at(at.checked_sub(1)).unwrap_or(0), order_at(Some(at))),
        Direction::Down => (order_at(Some(at))?, order_at(at.checked_add(1))),
    };
    let Some(upper) = upper else {
        return Some(lower + ORDER_STEP);
    };
    let halfway = (lower + upper).div_euclid(2);
    (halfway > lower && halfway < upper).then_some(halfway)
}

/// How something is moved among those in use: a place up or down, or straight to a place, the
/// first being 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moving {
    /// A place up or down.
    Way(Direction),
    /// To the place said, counted among those in use.
    To(i64),
}

/// That a place said is not one of those in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoSuchPlace;

/// Which of the `count` things in use the one at `from` is moved past, by its index among them,
/// and which way, to be moved as `moving` says. A place up or down passes the one next to it, and a
/// place passes whatever is in it now, so that what is put there comes just before it where it
/// moves up and just after it where it moves down. Nothing, where it would stay where it is: the
/// first moved up, the last moved down, or one put in the place it has.
///
/// # Errors
///
/// `NoSuchPlace` where `moving` is to a place before the first or past the last.
pub fn passing(
    from: usize,
    count: usize,
    moving: Moving,
) -> Result<Option<(usize, Direction)>, NoSuchPlace> {
    match moving {
        Moving::Way(direction) => Ok(match direction {
            Direction::Up => from.checked_sub(1),
            Direction::Down => from.checked_add(1).filter(|index| *index < count),
        }
        .map(|index| (index, direction))),
        Moving::To(place) => {
            let to = usize::try_from(place)
                .ok()
                .and_then(|place| place.checked_sub(1))
                .filter(|index| *index < count)
                .ok_or(NoSuchPlace)?;
            Ok(match to.cmp(&from) {
                std::cmp::Ordering::Less => Some((to, Direction::Up)),
                std::cmp::Ordering::Greater => Some((to, Direction::Down)),
                std::cmp::Ordering::Equal => None,
            })
        }
    }
}
