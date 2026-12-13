//! What a step makes of an id the site gives, which is written with its kind before it, as
//! `tournament/…`, where the API's addresses and answers name a thing by what comes after.

/// The part of `id` after its kind, or the whole of it where it says no kind.
pub fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}
