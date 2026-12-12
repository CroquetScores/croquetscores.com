//! How a cookie the site keeps for a reader is read back from a request: the language they chose
//! (language.rs), the theme (theme.rs), what the lists of tournaments were narrowed and sorted
//! by (`remembered_filter.rs`, `remembered_sorting.rs`), and what they said of the alerts of what's
//! new (`whats_new.rs`).
//!
//! Read here rather than by a crate of cookies, since all that is wanted is one value by its name,
//! and axum reads none of its own. It reads as the `cookie` package Fastify's reads with: the
//! first cookie of the name is the one, and a value in double quotes is the value inside them.
//! Unlike that package, [`cookie_of`] does not undo percent-encoding, since the site writes the
//! language and the theme with a language's tag or a theme's name and nothing that would need it,
//! so a value that has some was not written by the site and reads as nothing it offers either way.
//! What the lists were narrowed and sorted by is written with characters that do need it, and is
//! read by [`decoded_cookie_of`].

use axum::http::HeaderMap;
use axum::http::header::COOKIE;

/// The value of the cookie `name` that `headers` carry, or nothing where they carry none.
pub(crate) fn cookie_of(headers: &HeaderMap, name: &str) -> Option<String> {
    // A browser speaking HTTP/2 may send its cookies in several headers rather than one, so each
    // is read. Read leniently, rather than refused where it is not plain ASCII, because a browser
    // sends every cookie the reader has for the site in the one header: another's written in
    // letters beyond plain ASCII would otherwise hide the reader's choice, where the TypeScript
    // site still finds it.
    for header in headers.get_all(COOKIE) {
        let header = String::from_utf8_lossy(header.as_bytes());
        let found = header
            .split(';')
            .filter_map(|pair| pair.split_once('='))
            .find(|(named, _)| named.trim() == name);
        if let Some((_, value)) = found {
            let value = value.trim();
            return Some(
                value
                    .strip_prefix('"')
                    .and_then(|inside| inside.strip_suffix('"'))
                    .unwrap_or(value)
                    .to_owned(),
            );
        }
    }
    None
}

/// The value of the cookie `name` that `headers` carry, with its percent-encoding undone, as the
/// `cookie` package undoes it, for the cookies the site writes with characters that need it. A
/// value whose encoding cannot be undone is read as it was written, as that package reads it.
pub(crate) fn decoded_cookie_of(headers: &HeaderMap, name: &str) -> Option<String> {
    let written = cookie_of(headers, name)?;
    if !written.contains('%') {
        return Some(written);
    }
    let bytes = written.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let byte = bytes
                .get(at + 1..at + 3)
                .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit))
                .and_then(|hex| std::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            let Some(byte) = byte else {
                return Some(written);
            };
            read.push(byte);
            at += 3;
        } else {
            read.push(bytes[at]);
            at += 1;
        }
    }
    Some(String::from_utf8(read).unwrap_or(written))
}
