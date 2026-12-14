//! Escaping text for HTML, in a module of its own, as `escape.ts` is for the TypeScript site:
//! everything that writes HTML needs it, an email among them, and this needs nothing, so it can
//! be used by anything without one module of the web tier having to reach into another's.
//! Writing an address as JavaScript's encodeURI writes it is here for the same reason.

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

/// `path` as JavaScript's encodeURI writes it, which is how the TypeScript site writes an address
/// it lists or sends a reader on to: every byte of what is not a letter, a digit or one of the
/// marks an address may have written as a percent and its two hexadecimal digits, so that an
/// address with a letter outside ASCII in it is written as a browser and a search engine read one.
#[must_use]
pub fn encode_uri(path: &str) -> String {
    use std::fmt::Write as _;
    const LEFT_AS_THEY_ARE: &[u8] = b"-_.!~*'();/?:@&=+$,#";
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || LEFT_AS_THEY_ARE.contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
