//! Finding a slug that nothing else of its kind has.
//!
//! A thing of a tournament is found at a slug made from its name. Two names that are
//! not the same can make the same slug, and two things may even have the same name,
//! so a slug another thing of the tournament has is followed by `-01`, then `-02`, up
//! to `-99`, each written in two digits, and should all of them be taken, by the
//! thing's id's own characters, which nothing else has and so are never taken.
//!
//! A slug that is taken stays taken, a deleted thing's included, so that a link kept
//! to it never leads to another thing. That is for whatever adds the thing, which is
//! told which slugs the tournament's other things have: this is only the search.

use std::str::FromStr;

use crate::id::{Id, IdKind};
use crate::text::Slug;

// A slug somebody else has is followed by a number from 1 to this, each written in two
// digits.
const MOST_NUMBERED: u32 = 99;

/// Every slug a thing named `slug` may be found at, in the order they are tried: the
/// slug itself, then followed by `-01` to `-99`, then by the id's own characters, which
/// is never taken, since nothing else has them.
///
/// # Panics
///
/// Never in practice. What follows `slug` is a hyphen and two digits, or a hyphen and a
/// uuid in its plain form, which is lower case hex and hyphens, and none of those is
/// something making a slug would change, so a slug followed by them is a slug. If
/// `Slug` ever limits its length, that stops being so, and this is where it is found.
pub fn slugs_for<'a, K: IdKind>(slug: &'a Slug, id: &'a Id<K>) -> impl Iterator<Item = Slug> + 'a {
    let followed_by = move |ending: String| {
        Slug::from_str(&format!("{slug}-{ending}")).expect("a slug followed by more is a slug")
    };
    std::iter::once(slug.clone())
        .chain((1..=MOST_NUMBERED).map(move |number| followed_by(format!("{number:02}"))))
        .chain(std::iter::once(followed_by(id.uuid().to_owned())))
}

/// The first slug a thing named `slug` may be found at that none of `taken` is. Where
/// every one is, the last, which is the id's own characters.
///
/// The last is not looked for in `taken`: nothing else has a thing's id's characters, so
/// it is the thing's own whether it is listed or not. A caller that adds the same thing
/// twice is told so by the store, which refuses the second append.
///
/// # Panics
///
/// Never in practice: `slugs_for` always has a last.
#[must_use]
pub fn first_free<K: IdKind>(slug: &Slug, id: &Id<K>, taken: &[String]) -> Slug {
    let mut last = None;
    for candidate in slugs_for(slug, id) {
        if !taken.iter().any(|slug| slug == candidate.as_str()) {
            return candidate;
        }
        last = Some(candidate);
    }
    last.expect("the slugs a thing may be found at end with its own characters")
}
