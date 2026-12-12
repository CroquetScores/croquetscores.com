//! Which of a tournament's notes and commentaries a reader has read, as each was when they read it,
//! kept in their browser rather than by their account, as `read.ts` is for the TypeScript site:
//! most readers never sign in, and what is new to a player is new on the phone in their hand
//! (notes.feature, commentaries.feature). A note or a commentary is read once its page is opened
//! (note.rs, commentary.rs), and is new again once it changes, since what was read is no longer all
//! it says.
//!
//! Each kind is kept in a cookie of its own, holding a short entry for each thing read: the first
//! twelve hex digits of its id, which tell one from another as surely as a reader needs, and when
//! it last changed, in milliseconds written in base 36. A browser keeps no more than about 4,000
//! characters of a cookie, so only the most recently read are kept: one read so long ago that it
//! was forgotten is marked as new again, which is no harm. The cookies are the TypeScript site's,
//! entry for entry, so that a reader moved from one site to the other has read what they had.

use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::Response;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::cookies::cookie_of;
use crate::public::theme::{A_YEAR, KEPT_BY_THE_SERVER};

const NOTES_COOKIE: &str = "notes-read";
const COMMENTARIES_COOKIE: &str = "commentaries-read";

// Each entry is at most 21 characters with its separator, so this many is a little over 3,000 of
// them.
const MOST_REMEMBERED: usize = 150;

const SEPARATOR: char = '~';

/// What a reader has read of one kind, as each was when they read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    cookie: &'static str,
    entries: Vec<String>,
}

/// What a reader has read of each kind a tournament's pages mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reads {
    /// What the reader has read of the tournament's notes.
    pub notes: Read,
    /// What the reader has read of the tournament's commentaries.
    pub commentaries: Read,
}

// An entry as this writes one: twelve hex digits, a full stop, and one to eleven digits of base
// 36. Anything else in the cookie is not, and is left out rather than trusted.
fn is_an_entry(entry: &str) -> bool {
    let Some((key, changed)) = entry.split_once('.') else {
        return false;
    };
    key.len() == 12
        && key
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        && (1..=11).contains(&changed.len())
        && changed
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
}

// The first twelve hex digits of the id's uuid, the kind before it and the hyphens in it left out.
fn key_of(id: &str) -> String {
    let uuid = id.split_once('/').map_or(id, |(_, uuid)| uuid);
    uuid.chars().filter(|each| *each != '-').take(12).collect()
}

// A number written in base 36 as JavaScript's `toString(36)` writes it, in lower case.
fn base_36(number: i64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let negative = number < 0;
    let mut left = number.unsigned_abs();
    let mut written = Vec::new();
    loop {
        let digit = usize::try_from(left % 36).unwrap_or_default();
        written.push(DIGITS[digit]);
        left /= 36;
        if left == 0 {
            break;
        }
    }
    if negative {
        written.push(b'-');
    }
    written.reverse();
    String::from_utf8(written).unwrap_or_default()
}

fn entry_of(id: &str, changed_at: ReadOnlyDate) -> String {
    format!("{}.{}", key_of(id), base_36(changed_at.to_millis()))
}

fn read_of(headers: &HeaderMap, cookie: &'static str) -> Read {
    Read {
        cookie,
        entries: cookie_of(headers, cookie)
            .unwrap_or_default()
            .split(SEPARATOR)
            .filter(|entry| is_an_entry(entry))
            .map(str::to_owned)
            .collect(),
    }
}

/// What the reader's browser, by the request's `headers`, says they have read of every kind.
#[must_use]
pub fn reads_of(headers: &HeaderMap) -> Reads {
    Reads {
        notes: read_of(headers, NOTES_COOKIE),
        commentaries: read_of(headers, COMMENTARIES_COOKIE),
    }
}

impl Read {
    /// Whether the reader has read the thing with the id `id` as it was when it last changed, at
    /// `changed_at`.
    #[must_use]
    pub fn has_read(&self, id: &str, changed_at: ReadOnlyDate) -> bool {
        let entry = entry_of(id, changed_at);
        self.entries.contains(&entry)
    }

    /// Whether any of `things`, each its id and when it last changed, is one the reader has not
    /// read as it is now.
    #[must_use]
    pub fn any_unread<'a>(
        &self,
        mut things: impl Iterator<Item = (&'a str, ReadOnlyDate)>,
    ) -> bool {
        things.any(|(id, changed_at)| !self.has_read(id, changed_at))
    }

    /// What the reader has read once they have read the thing with the id `id` as it is now, its
    /// earlier entry, if it had one, taken out, and the cookie that keeps it in their browser.
    ///
    /// # Panics
    ///
    /// Never in practice: only where the cookie is not a header's value, and it is made of hex
    /// digits, base 36, full stops and tildes alone.
    #[must_use]
    pub fn remembering(&self, id: &str, changed_at: ReadOnlyDate) -> (Self, HeaderValue) {
        let key = format!("{}.", key_of(id));
        let mut entries: Vec<String> = self
            .entries
            .iter()
            .filter(|entry| !entry.starts_with(&key))
            .cloned()
            .collect();
        entries.push(entry_of(id, changed_at));
        let beyond = entries.len().saturating_sub(MOST_REMEMBERED);
        entries.drain(..beyond);
        let kept = format!(
            "{}={}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
            self.cookie,
            entries.join(&SEPARATOR.to_string())
        );
        // Made of hex digits, base 36, full stops and tildes alone, so always a header's value.
        let cookie =
            HeaderValue::from_str(&kept).expect("A cookie of entries is a header's value.");
        (
            Self {
                cookie: self.cookie,
                entries,
            },
            cookie,
        )
    }
}

/// `response`, with the cookie that keeps what the reader has read laid on it.
#[must_use]
pub fn with_read_kept(mut response: Response, cookie: HeaderValue) -> Response {
    response.headers_mut().append(SET_COOKIE, cookie);
    response
}
