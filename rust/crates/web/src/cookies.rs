//! How a cookie the site keeps for a reader is read back from a request: the language they chose
//! (language.rs) and the theme (theme.rs).
//!
//! Read here rather than by a crate of cookies, since all that is wanted is one value by its name,
//! and axum reads none of its own. It reads as the `cookie` package Fastify's reads with: the
//! first cookie of the name is the one, and a value in double quotes is the value inside them.
//! Unlike that package it does not undo percent-encoding, since the site writes these cookies
//! with a language's tag or a theme's name and nothing that would need it, so a value that has
//! some was not written by the site and reads as nothing it offers either way.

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
