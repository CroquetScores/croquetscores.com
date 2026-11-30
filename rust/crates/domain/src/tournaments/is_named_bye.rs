//! Whether a name names a bye rather than a person.

use crate::common::trim::trim;

// What follows "bye" in a number the old sites' managers numbered theirs by: a space or a hyphen
// and digits, or a space and digits in brackets.
fn is_numbering(rest: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    rest.is_empty()
        || rest.strip_prefix([' ', '-']).is_some_and(digits)
        || rest
            .strip_prefix(" (")
            .and_then(|inside| inside.strip_suffix(')'))
            .is_some_and(digits)
}

/// Whether `name` names a bye rather than a person, which a player is refused for, in a
/// tournament of teams as in any other: "bye", in any case, or "bye" numbered the ways the old
/// sites' managers numbered theirs, as "Bye 2", "Bye-2" and "Bye (2)". Nothing else is, however it
/// begins: Bob Bye is a person, and so is "Bye / Bassett", the pair he plays with.
#[must_use]
pub fn is_named_bye(name: &str) -> bool {
    let name = trim(name);
    // "bye" in any case, which is the three ASCII letters in either case and no other letters
    // that fold to them, as the old site's pattern ignores case.
    name.get(..3)
        .is_some_and(|bye| bye.eq_ignore_ascii_case("bye"))
        && is_numbering(&name[3..])
}
