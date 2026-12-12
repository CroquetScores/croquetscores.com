//! Every word a page shows comes from a catalogue for the reader's language, looked up by what
//! the word is for, so that a page can be put into another language by adding a catalogue and
//! by nothing else.
//!
//! What a catalogue is made of is here, and the saying of a word in a language with what fills
//! it in, which an email is written with (`email_writer.rs`), and which language a request is
//! answered in (`language_and_theme.feature`).
//!
//! Which language is the browser's to say until the reader says otherwise. A browser lists the
//! languages its reader reads, best first, and the reader gets the first the site has, a regional
//! form such as en-AU counting as the language it is a form of, or the site's first language
//! where it has none of them. A choice made in the footer is kept in a cookie and outranks the
//! browser, as the theme's does.
//!
//! It is decided once, as a request arrives. The TypeScript site does that with a decoration of
//! Fastify's request and a hook; here it is a layer over the router, which keeps what it decided
//! in the request's extensions, and the answer's, where [`speaking_of`] reads it. A layer, as
//! `reader.rs` is one, so that a page and what answers its failure, which is laid outside the
//! pages and sees only the answer, are drawn in the same language.
use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::{Extensions, HeaderMap};
use axum::middleware::{Next, from_fn};
use axum::response::Response;

use crate::cookies::cookie_of;

/// Words for one language, by what each is for. `{name}` is filled in when said.
pub type Words = HashMap<String, String>;

/// Which way a language is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From left to right, as English is.
    LeftToRight,
    /// From right to left, as Arabic is.
    RightToLeft,
}

/// A language the site is written in, and its words.
#[derive(Debug, Clone)]
pub struct Language {
    /// Its tag, as a page's lang attribute and a browser's Accept-Language say it.
    pub tag: &'static str,
    /// Its name, written in itself, which is how a reader looks for it.
    pub name: &'static str,
    /// Which way it is written.
    pub direction: Direction,
    /// Its words, by what each is for.
    pub words: Words,
}

/// The words of a catalogue from its entries, each being what the words are for and then the
/// words.
///
/// # Panics
///
/// Where two entries are for the same thing, since one of them would otherwise be lost without
/// a word said. The TypeScript catalogues refuse a key written twice by hand, being object
/// literals, but not one written by hand that a name taken from the domain then overwrites;
/// here neither is let through, and every language's feature reads its catalogue, so a
/// catalogue with one fails there before a page could.
pub fn words<K: Into<String>, V: Into<String>>(entries: impl IntoIterator<Item = (K, V)>) -> Words {
    let mut words = Words::new();
    for (key, said) in entries {
        let key = key.into();
        assert!(
            !words.contains_key(&key),
            "The catalogue has two entries for {key}."
        );
        words.insert(key, said.into());
    }
    words
}

/// The `dir` attribute for a page in `language`, with its leading space, or nothing.
#[must_use]
pub fn direction_attribute(language: &Language) -> &'static str {
    match language.direction {
        Direction::LeftToRight => "",
        Direction::RightToLeft => r#" dir="rtl""#,
    }
}

/// The `dir` attribute for the name of `language` where it is set among the names of others,
/// with its leading space. Said whichever way it is written, unlike a page's, since a name is set
/// in a list whose own direction is the page's, and may be the other.
#[must_use]
pub fn name_direction_attribute(language: &Language) -> &'static str {
    match language.direction {
        Direction::LeftToRight => r#" dir="ltr""#,
        Direction::RightToLeft => r#" dir="rtl""#,
    }
}

/// What it takes to say things in a language: the language, and every language the site offers,
/// the first being the one it falls back to.
#[derive(Debug, Clone, Copy)]
pub struct Speaking<'a> {
    /// The language spoken.
    pub language: &'a Language,
    /// Every language the site offers, the first being the one it falls back to.
    pub offered: &'a [Language],
}

/// Speaking in `language`, falling back to the first of `offered` for a word it has not got.
#[must_use]
pub fn speaking_in<'a>(language: &'a Language, offered: &'a [Language]) -> Speaking<'a> {
    Speaking { language, offered }
}

impl Speaking<'_> {
    fn words_for(&self, key: &str) -> Option<&str> {
        self.language
            .words
            .get(key)
            .or_else(|| self.offered.first()?.words.get(key))
            .map(String::as_str)
    }

    /// Whether there are words for `key`, for what a page may or may not have.
    #[must_use]
    pub fn knows(&self, key: &str) -> bool {
        self.words_for(key).is_some()
    }

    /// The words for `key`, with each `{name}` in them filled from `fill`. A name `fill` has
    /// nothing for is left as it is written, and what is filled in is not read again for names
    /// of its own.
    ///
    /// # Panics
    ///
    /// Where neither the language nor the one it falls back to has words for `key`, which is a
    /// mistake in whatever asked, as the TypeScript site's `say` throws for it. Whoever cannot
    /// be sure asks `knows` first.
    #[must_use]
    pub fn say(&self, key: &str, fill: &HashMap<&str, &str>) -> String {
        let words = self
            .words_for(key)
            .unwrap_or_else(|| panic!("No words for {key}."));
        filled_in(words, fill)
    }
}

// Each `{name}` in `words` filled from `fill`. A name is the ASCII letters, digits and
// underscores the TypeScript site's `\w` takes, so a brace around anything else, such as a
// Greek word, is left as written; and a brace that does not close a name is passed over one
// character at a time, so that `{{name}` still fills the second.
fn filled_in(words: &str, fill: &HashMap<&str, &str>) -> String {
    let mut said = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find('{') {
        said.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let length = after
            .bytes()
            .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            .count();
        let name = &after[..length];
        match fill.get(name) {
            Some(value) if length > 0 && after[length..].starts_with('}') => {
                said.push_str(value);
                rest = &after[length + 1..];
            }
            _ => {
                said.push('{');
                rest = after;
            }
        }
    }
    said.push_str(rest);
    said
}

/// The name of the cookie a reader's choice of language is kept in.
pub const LANGUAGE_COOKIE: &str = "language";

// The languages a browser asks for, best first, lower-cased. A weight of nothing counts as the
// most wanted, and a weight of zero, or one that cannot be read, as not wanted at all; among
// equals, the order the browser gave them is kept. A browser that will take anything has asked
// for nothing in particular, so `*` is left out.
fn asked_for(headers: &HeaderMap) -> Vec<String> {
    // Read across every header of the name, as Node joins them for the TypeScript site, and
    // leniently, as Node reads a header byte by byte: a tag written beyond plain ASCII names no
    // language the site offers, and is no reason to lose those beside it that do.
    let header = headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .map(|header| String::from_utf8_lossy(header.as_bytes()))
        .collect::<Vec<_>>()
        .join(",");
    let mut asked = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.split(';').map(str::trim);
            let tag = pieces.next().unwrap_or_default().to_lowercase();
            let weight = pieces
                .find_map(|parameter| parameter.strip_prefix("q="))
                .map_or(1.0, weight_of);
            let wanted = !tag.is_empty() && tag != "*" && weight > 0.0;
            wanted.then_some((tag, weight))
        })
        .collect::<Vec<_>>();
    // A stable sort, so that languages wanted as much as each other keep the browser's order.
    asked.sort_by(|(_, first), (_, second)| second.total_cmp(first));
    asked.into_iter().map(|(tag, _)| tag).collect()
}

// A weight as HTTP has a browser write it, digits and a point. Anything else is one nobody can
// read, and counts for nothing; Rust would otherwise read "inf" and "NaN" as numbers, which no
// browser means as a weight. The TypeScript site reads it with JavaScript's Number, which takes a
// weight written with an exponent, such as 5e-1, as well; no browser writes one, and HTTP does
// not allow it, so it is read here as the nonsense it would be.
fn weight_of(written: &str) -> f64 {
    let written = written.trim();
    let readable = !written.is_empty()
        && written
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.');
    if readable {
        written.parse().unwrap_or(0.0)
    } else {
        0.0
    }
}

/// The language among those `offered` whose tag is `tag`, in any case, and not a form of it: how
/// a language the reader chose is found, since the site offers the choice by these tags alone.
pub(crate) fn offered_as<'a>(tag: &str, offered: &'a [Language]) -> Option<&'a Language> {
    offered
        .iter()
        .find(|language| language.tag.eq_ignore_ascii_case(tag))
}

fn base_of(tag: &str) -> &str {
    tag.split('-').next().unwrap_or(tag)
}

/// The language `tag` names among those `offered`, as a browser's is read: the tag itself, then
/// the language it is a form of, then another form of that. Nothing where the site has none of
/// them, so that whoever asked decides whether that is a refusal or a fall back.
///
/// The last is for a browser asking for Arabic, or for Arabic as Saudi Arabia writes it, which
/// gets the Arabic the site has even though that is one country's: the reader asked for the
/// language, and a form of it is nearer than the site's first. Tried last, so that a language
/// offered as the tag itself, or as the language it is a form of, wins over it.
#[must_use]
pub fn language_named<'a>(tag: &str, offered: &'a [Language]) -> Option<&'a Language> {
    let base = base_of(tag);
    offered_as(tag, offered)
        .or_else(|| offered_as(base, offered))
        .or_else(|| {
            offered
                .iter()
                .find(|language| base_of(language.tag).eq_ignore_ascii_case(base))
        })
}

/// The language a request with `headers` is answered in, among those `offered`, the first of
/// which is the one it falls back to.
///
/// # Panics
///
/// Where nothing is offered, which is a mistake in putting the site together.
#[must_use]
pub fn language_for<'a>(headers: &HeaderMap, offered: &'a [Language]) -> &'a Language {
    // Read only as the tag of a language offered, and not as a form of one, since the site writes
    // the cookie only with such a tag: anything else was not chosen here.
    let chosen = cookie_of(headers, LANGUAGE_COOKIE).and_then(|tag| offered_as(&tag, offered));
    chosen
        .or_else(|| {
            asked_for(headers)
                .iter()
                .find_map(|tag| language_named(tag, offered))
        })
        .or_else(|| offered.first())
        .expect("The site offers no language.")
}

/// What a request's extensions, and its answer's, keep of the language it is answered in: every
/// language offered, shared rather than copied for each request, and which of them it is.
#[derive(Debug, Clone)]
struct Spoken {
    offered: Arc<[Language]>,
    chosen: usize,
}

/// The router given, with every request it answers spoken to in the language [`language_for`]
/// decides among `offered`, the first of which is the one it falls back to. A route, a fallback
/// or a router merged or nested after this is not covered, so it is laid once the pages are on
/// the router.
///
/// # Panics
///
/// Where nothing is offered, which is a mistake in putting the site together, and is better
/// found as the site is put together than at its first request.
pub fn speak_to_requests<S>(router: Router<S>, offered: Vec<Language>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    assert!(!offered.is_empty(), "The site offers no language.");
    let offered: Arc<[Language]> = offered.into();
    router.layer(from_fn(move |request: Request, next: Next| {
        let offered = Arc::clone(&offered);
        async move { spoken_to(offered, request, next).await }
    }))
}

async fn spoken_to(offered: Arc<[Language]>, mut request: Request, next: Next) -> Response {
    let language = language_for(request.headers(), &offered);
    let chosen = offered
        .iter()
        .position(|offer| std::ptr::eq(offer, language))
        .expect("The language decided on is one of those offered.");
    let spoken = Spoken { offered, chosen };
    request.extensions_mut().insert(spoken.clone());
    let mut response = next.run(request).await;
    // Kept on the answer as well, since whatever is laid outside this layer, such as what answers
    // a failure with a page, sees the answer and not the request this layer handed on. Fastify's
    // error handler is handed the request, which is why the TypeScript site needs no such thing.
    response.extensions_mut().insert(spoken);
    response
}

/// What the request, or the answer, with `extensions` is spoken to in.
///
/// # Panics
///
/// Where the request was never spoken to: see [`speak_to_requests`]. The TypeScript site answers
/// a request that failed before its hook in the site's first language, since Fastify can fail to
/// read a request before any hook is run. Nothing reaches a route here without passing the
/// layers over it, so a request with none was put on a router without the layer laid over it: a
/// mistake in putting the site together, and not something a reader sent, and there is no
/// language here to fall back to, since the languages offered are kept with what was decided.
#[must_use]
pub fn speaking_of(extensions: &Extensions) -> Speaking<'_> {
    let spoken = extensions
        .get::<Spoken>()
        .expect("The request has not been spoken to in any language.");
    speaking_in(&spoken.offered[spoken.chosen], &spoken.offered)
}
