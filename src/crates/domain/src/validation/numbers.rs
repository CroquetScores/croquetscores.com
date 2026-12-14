//! Numbers as JavaScript holds them, which is as one kind of number, since that is how the numbers
//! already kept were written.

/// The most whole number JavaScript holds exactly: 2 to the 53rd, less one.
const MOST_SAFE: f64 = 9_007_199_254_740_991.0;

/// Whether `given` is a whole number JavaScript holds exactly
/// (`Number.isSafeInteger`): so that a number kept is the number that was given.
#[must_use]
pub(crate) fn is_safe_integer(given: f64) -> bool {
    given.is_finite() && given.fract() == 0.0 && given.abs() <= MOST_SAFE
}
