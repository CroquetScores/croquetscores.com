//! Escaping text for HTML, in a module of its own, as `escape.ts` is for the TypeScript site:
//! everything that writes HTML needs it, an email among them, and this needs nothing, so it can
//! be used by anything without one module of the web tier having to reach into another's.

/// `text`, with every character that HTML reads as markup written as the character it stands
/// for, so that it is read as text wherever it is put, inside an attribute included.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}
