//! Counting characters as a reader counts them.
//!
//! A name, a password or a tournament's subtitle is held to a length, and the
//! length is counted in characters as whoever typed it sees them, not in the code
//! points a computer keeps them as. A letter with its accent typed after it is two
//! code points and one character; a flag, or a thumb with a skin tone, is several
//! and one. Counted any other way, what somebody typed would be refused, or let
//! through, for how their keyboard spelled it rather than for what they wrote.
//!
//! It is to be counted one way everywhere, so that a rule on one thing's length and
//! a rule on another's mean the same by a character. Nothing is held to a length
//! in Rust yet, and what is ported later counts with this and not with the length of
//! the text or the number of its code points.
//!
//! What counts as one character is Unicode's rule for it, which changes between
//! versions of Unicode, and what the old site counts is by the version its runtime
//! has. Production's is 17.0, and so is the segmentation crate's: that is what
//! keeps the two counting alike. A crate older than the runtime counts a newer
//! sequence as several, and one newer counts what the runtime counts as several as
//! one, so `UNICODE_VERSION` is said, and a scenario fails when it is not 17.0.
//! The comparison with the old site is then made again before it is let pass.

use unicode_segmentation::UnicodeSegmentation;

/// The version of Unicode that characters are counted by: major, minor, update.
pub const UNICODE_VERSION: (u64, u64, u64) = unicode_segmentation::UNICODE_VERSION;

/// How many characters `text` holds, as whoever typed it sees them.
#[must_use]
pub fn characters_in(text: &str) -> usize {
    text.graphemes(true).count()
}
