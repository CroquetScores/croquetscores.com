//! Taking whitespace off the ends of what was typed.
//!
//! What somebody types into a box often has a space or a line break at either end,
//! which was not meant, so a value is kept without them. It is the ends only: a
//! line break or an indent within a text can be Markdown, or a gap between two
//! words, and is kept as it was written.
//!
//! What counts as whitespace is not what every language counts. The 25 characters
//! JavaScript calls white space or a line terminator are taken off, as they always
//! have been, and Rust's `str::trim` takes off another 25, so using it would keep a
//! title differently from those kept before. Two differ: the byte order mark,
//! `U+FEFF`, is taken off here and not by Rust, and the next line, `U+0085`, is kept
//! here and taken off by Rust.

/// Whether `character` is taken off an end: white space, or a line terminator, as
/// JavaScript has them.
#[must_use]
pub fn is_whitespace(character: char) -> bool {
    match character {
        // The only two on which it and Rust differ.
        '\u{feff}' => true,
        '\u{85}' => false,
        other => other.is_whitespace(),
    }
}

/// `text` without the whitespace at either end.
#[must_use]
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_whitespace)
}
