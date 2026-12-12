//! What a scenario writes for a character that cannot be seen or told from another that looks
//! the same: `\u` and four hexadecimal digits, `\n` for a line break, and `\\` for a backslash.
//! Included by the steps that take text, so that it is said the one way.

/// The text the scenario wrote as `written`, with each character it wrote that way put back.
///
/// # Panics
///
/// Where `written` has a backslash that is not followed by `n`, another backslash, or `u` and four
/// hexadecimal digits, or the four digits are not a character.
pub fn unescape(written: &str) -> String {
    let mut text = String::new();
    let mut characters = written.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }
        match characters.next() {
            Some('n') => text.push('\n'),
            Some('\\') => text.push('\\'),
            Some('u') => {
                let digits: String = characters.by_ref().take(4).collect();
                // Exactly four, and hexadecimal: a shorter one, or one with a sign
                // in it, would be read as another character and say nothing.
                assert!(
                    digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()),
                    "\\u{digits} is not four hexadecimal digits"
                );
                let code = u32::from_str_radix(&digits, 16)
                    .unwrap_or_else(|_| panic!("\\u{digits} is not a character"));
                text.push(
                    char::from_u32(code)
                        .unwrap_or_else(|| panic!("\\u{digits} is not a character")),
                );
            }
            other => panic!(
                "\\{} is not something a scenario can write",
                other.map_or_else(String::new, String::from)
            ),
        }
    }
    text
}
