//! How a step narrows what it looks for to exactly the words it names, rather than to anything
//! whose words hold them: "Open" is in every tournament's name in some scenarios. The TypeScript
//! steps write a `RegExp` of the words escaped, or pass `exact: true`; playwright-rs's `filter`
//! takes text and not a pattern, so the pattern is written into a selector instead
//! ([`pattern_in_selector`]).
use playwright_rs::protocol::GetByRoleOptions;

use super::modal_dialog::pattern_in_selector;

/// `words` escaped as the TypeScript steps escape them, so that a pattern made of them matches
/// them and nothing else.
pub fn escaped(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    escaped
}

/// A pattern matching `words` as they are, the whole of them and nothing more, written as
/// Playwright reads a pattern in a selector.
pub fn whole_words(words: &str) -> String {
    pattern_in_selector(&format!("^{}$", escaped(words)))
}

/// What reads `words` and nothing else, as a selector to narrow a locator by.
pub fn exactly(words: &str) -> String {
    format!("internal:has-text={}", whole_words(words))
}

/// What has the role asked for and is named `name`, exactly.
pub fn exact_role(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name).exact(true)
}
