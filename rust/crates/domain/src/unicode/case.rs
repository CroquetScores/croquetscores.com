//! What lower case and upper case are to the old site, which is Unicode 17.0.
//!
//! The standard library's case mapping is of a newer Unicode, which maps 41
//! characters that the old site's runtime leaves as they are: letters that gained a
//! capital or a small form after 17.0, and characters 17.0 does not know at all. A
//! tournament's name is refused all in lower case or all in capitals, so a name with
//! one of these in it is cased by the old site's mapping and not the newer one.
//!
//! Made by listing every code point except the surrogates and keeping those whose
//! lower case or upper case, taken alone, the standard library of Rust 1.100.1 (the
//! toolchain pinned in `rust-toolchain.toml`) and Node 22.23.3 (production's) give
//! differently. To make it again, do that with the
//! toolchain and the runtime then in use, and keep every range this has.

use std::borrow::Cow;

use super::ranges;

/// The first and last code point of each run, in order, 13 of them.
const RANGES: &[(u32, u32)] = &[
    (0x277, 0x277),
    (0x27C, 0x27C),
    (0xA7DD, 0xA7DD),
    (0xA7E2, 0xA7E2),
    (0xAB4B, 0xAB4C),
    (0xAB6C, 0xAB6D),
    (0x1DF40, 0x1DF41),
    (0x1DF48, 0x1DF4B),
    (0x1DF4D, 0x1DF4E),
    (0x1DF51, 0x1DF52),
    (0x1DF68, 0x1DF6F),
    (0x1DF72, 0x1DF7F),
    (0x1DF95, 0x1DF95),
];

const _: () = assert!(
    ranges::in_order(RANGES),
    "the ranges are not in order, or overlap, or end before they begin"
);

/// `text` with every character that is cased differently by the standard library
/// than by the old site put aside, which is for a question of whether the text is in
/// lower case or in upper case, or has a case at all: a character the old site does not
/// case is left as it was, and one put aside is one that stays as it was whichever
/// case is asked for.
pub(crate) fn as_the_old_site_cases(text: &str) -> Cow<'_, str> {
    if !text
        .chars()
        .any(|character| ranges::contains(RANGES, character))
    {
        return Cow::Borrowed(text);
    }
    Cow::Owned(
        text.chars()
            .map(|character| {
                if ranges::contains(RANGES, character) {
                    '\0'
                } else {
                    character
                }
            })
            .collect(),
    )
}
